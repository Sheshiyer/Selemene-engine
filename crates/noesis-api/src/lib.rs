//! Noesis API -- Axum HTTP server for the Tryambakam Noesis platform
//!
//! Wires up the orchestrator, cache, auth, and metrics into a unified REST API.
//! All engine calculations and workflow executions are exposed through versioned
//! JSON endpoints under `/api/v1/`.

#![allow(clippy::result_large_err)]

mod billing;
mod biofield_client;
mod capabilities;
pub mod cf_access;
pub mod clerk;
mod config;
pub mod desktop_auth;
pub mod engine_requirements;
pub mod error;
pub mod error_mapper;
mod handlers;
mod living_reading_publication;
mod logging;
mod middleware;
pub mod reading;
pub use middleware::ApiKeyPrincipal;
pub mod workflow_parity;

pub use billing::{
    reset_billing_emitter, set_billing_emitter, BillingEventEmitter, DodoWebhookEmitter,
    NoopBillingEmitter, StripeWebhookEmitter,
};
pub use biofield_client::{BiofieldAnalyzeRequest, BiofieldClient};

// Re-export configuration and logging for main.rs
pub use config::{ApiConfig, BillingMode};
pub use error_mapper::{ErrorMapper, ErrorResponse};
pub use logging::{init_tracing, init_tracing_json};

use axum::{
    extract::{rejection::JsonRejection, DefaultBodyLimit, Json, Multipart, Path, State},
    http::{HeaderValue, Method, StatusCode},
    middleware as axum_middleware,
    response::IntoResponse,
    routing::{delete, get, patch, post, put},
    Extension, Router,
};
use base64::Engine as _;
use chrono::{
    Datelike, LocalResult, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Timelike,
};
use chrono_tz::Tz;
use noesis_auth::{AuthService, AuthUser};
use noesis_cache::CacheManager;
use noesis_core::{
    BiofieldResultSchema, BiorhythmResultSchema, Coordinates, EngineError, EngineInput,
    EngineOutput, EngineResultData, EnneagramResultSchema, FaceReadingResultSchema,
    FinancialBiosensorResultSchema, GeneKeysResultSchema, HumanDesignResultSchema,
    IChingResultSchema, NadabrahmanResultSchema, NumerologyResultSchema, PanchangaResultSchema,
    Precision, SacredGeometryResultSchema, SigilForgeResultSchema, TarotResultSchema,
    TransitsResultSchema, ValidationResult, VedicClockResultSchema, VimshottariResultSchema,
    WorkflowResult,
};
use noesis_data::models::reading::NewReading;
use noesis_data::repositories::admin_repository::AdminRepository;
use noesis_data::repositories::billing_repository::BillingRepository;
use noesis_data::repositories::biofield_repository::BiofieldRepository;
use noesis_data::repositories::readings_repository::ReadingsRepository;
use noesis_data::repositories::usage_repository::UsageRepository;
use noesis_data::repositories::user_repository::UserRepository;
use noesis_metrics::NoesisMetrics;
use noesis_orchestrator::workflow::registry::WorkflowRegistry;
use noesis_orchestrator::{EphemerisCalculator, HDPlanet, WorkflowOrchestrator};
use sentry_tower::{NewSentryLayer, SentryHttpLayer};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use workflow_parity::log_workflow_registry_parity;

// ---------------------------------------------------------------------------
// OpenAPI documentation
// ---------------------------------------------------------------------------

#[derive(OpenApi)]
#[openapi(
    paths(
        health_handler,
        readiness_handler,
        dependency_health_handler,
        status_handler,
        vedic_chart_handler,
        vedic_lineage_handler,
        list_engines_handler,
        engine_capabilities_handler,
        calculate_handler,
        face_reading_upload_handler,
        validate_handler,
        engine_info_handler,
        list_workflows_handler,
        workflow_execute_handler,
        birth_blueprint_execute_doc,
        daily_practice_execute_doc,
        decision_support_execute_doc,
        self_inquiry_execute_doc,
        creative_expression_execute_doc,
        full_spectrum_execute_doc,
        workflow_info_handler,
        handlers::users::get_me,
        handlers::users::get_my_usage,
        handlers::users::update_me,
        handlers::admin::get_session,
        handlers::admin::list_users,
        handlers::admin::update_user_state,
        handlers::admin::update_user_tier,
        handlers::admin::update_user_roles,
        handlers::admin::api_key_tiers,
        handlers::admin::list_api_keys,
        handlers::admin::create_api_key,
        handlers::admin::revoke_api_key,
        handlers::admin::rotate_api_key,
        handlers::admin::delete_api_key,
        handlers::admin::history_sync_users,
        handlers::admin::history_sync_devices,
        handlers::admin::history_sync_events,
        handlers::admin::usage_summary,
        handlers::admin::analytics_summary,
        handlers::admin::analytics_timeseries,
        handlers::admin::analytics_breakdown,
        handlers::admin::analytics_top_consumers,
        handlers::admin::system_health,
        handlers::admin::system_services,
        handlers::admin::system_workflows,
        handlers::admin::system_cache,
        handlers::admin::list_audit_events,
        handlers::admin::get_audit_event,
        handlers::admin::list_audit_actions,
        handlers::admin::ephemeris_checksums,
        handlers::auth::register,
        handlers::auth::login,
        handlers::auth::forgot_password,
        handlers::auth::reset_password,
        handlers::auth::change_password,
        handlers::witness_requests::status,
        handlers::witness_requests::enqueue,
        handlers::shared_identity::context,
        handlers::shared_identity::update_context,
        handlers::shared_identity::profile,
        handlers::shared_identity::update_profile,
        handlers::shared_identity::calculate,
        handlers::shared_identity::readings,
        handlers::shared_identity::reading,
        handlers::shared_identity::create_enrollment,
        handlers::shared_identity::claim_enrollment,
        handlers::shared_identity::confirm_enrollment,
        handlers::shared_identity::start_email_link,
        handlers::shared_identity::complete_email_link,
        handlers::desktop_auth::authorize,
        handlers::desktop_auth::token,
        handlers::desktop_auth::revoke,
        handlers::biofield::create_session,
        handlers::biofield::close_session,
        handlers::biofield::get_session,
        handlers::biofield::create_capture,
        handlers::biofield::list_readings,
        handlers::biofield::get_reading,
        handlers::biofield::reprocess_reading,
        handlers::biofield::list_baselines,
        handlers::biofield::create_baseline,
        handlers::biofield::create_export,
        handlers::assets::generate,
        handlers::assets::start_job,
        handlers::assets::get_job,
    ),
    components(
        schemas(
            EngineInput,
            ApiEngineInput,
            EngineOutput,
            EngineResultData,
            PanchangaResultSchema,
            NumerologyResultSchema,
            BiorhythmResultSchema,
            HumanDesignResultSchema,
            GeneKeysResultSchema,
            VimshottariResultSchema,
            BiofieldResultSchema,
            VedicClockResultSchema,
            FaceReadingResultSchema,
            NadabrahmanResultSchema,
            TransitsResultSchema,
            EnneagramResultSchema,
            TarotResultSchema,
            IChingResultSchema,
            SacredGeometryResultSchema,
            SigilForgeResultSchema,
            noesis_core::SigilForgeMethodSchema,
            noesis_core::SigilForgeSvgPreviewSchema,
            noesis_core::SigilForgeImageMetadataSchema,
            noesis_core::SigilForgeGeneratedImageSchema,
            FinancialBiosensorResultSchema,
            ValidationResult,
            WorkflowResult,
            ApiEngineOutputResponse,
            ApiWitnessPrompt,
            ApiWorkflowResultResponse,
            ApiWorkflowEngineResult,
            HealthResponse,
            ReadinessResponse,
            DependencyHealthResponse,
            DependencyHealthEntry,
            StatusResponse,
            WorkflowSummary,
            EngineInfoResponse,
            EngineListResponse,
            EngineCapabilitiesResponse,
            WorkflowListResponse,
            WorkflowInfoResponse,
            VedicChartBundleResponseSchema,
            VedicLineageRequestSchema,
            VedicLineageResponseSchema,
            BirthBlueprintSynthesisSchema,
            DailyPracticeSynthesisSchema,
            DecisionSupportSynthesisSchema,
            SelfInquirySynthesisSchema,
            CreativeExpressionSynthesisSchema,
            FullSpectrumSynthesisSchema,
            BirthBlueprintWorkflowResultSchema,
            DailyPracticeWorkflowResultSchema,
            DecisionSupportWorkflowResultSchema,
            SelfInquiryWorkflowResultSchema,
            CreativeExpressionWorkflowResultSchema,
            FullSpectrumWorkflowResultSchema,
            FaceUploadResponse,
            ErrorResponse,
            handlers::users::UserResponse,
            handlers::users::LocationResponse,
            handlers::users::UpdateUserRequest,
            handlers::users::UserUsageWindowSummary,
            handlers::users::UserUsageEngineEntry,
            handlers::users::UserUsageResponse,
            handlers::admin::AdminSessionResponse,
            handlers::admin::AdminUsersResponse,
            handlers::admin::AdminUserItem,
            handlers::admin::UpdateUserStateRequest,
            handlers::admin::UpdateUserStateResponse,
            handlers::admin::UpdateUserTierRequest,
            handlers::admin::UpdateUserTierResponse,
            handlers::admin::UpdateUserRolesRequest,
            handlers::admin::UpdateUserRolesResponse,
            handlers::admin::AdminApiKeysResponse,
            handlers::admin::AdminApiKeyItem,
            handlers::admin::AdminKeyTier,
            handlers::admin::CreateApiKeyRequest,
            handlers::admin::CreateApiKeyResponse,
            handlers::admin::RotateApiKeyResponse,
            handlers::admin::AdminHistorySyncUsersResponse,
            handlers::admin::AdminHistorySyncUserItem,
            handlers::admin::AdminHistorySyncDevicesResponse,
            handlers::admin::AdminHistorySyncDeviceItem,
            handlers::admin::AdminHistorySyncEventsResponse,
            handlers::admin::AdminHistorySyncEventItem,
            handlers::admin::AdminUsageWindowSummary,
            handlers::admin::AdminUsageEngineEntry,
            handlers::admin::AdminUsageTopUserEntry,
            handlers::admin::AdminUsageDailyPoint,
            handlers::admin::AdminUsageTierEntry,
            handlers::admin::AdminUsageSummaryResponse,
            handlers::admin::AdminAnalyticsSummaryResponse,
            handlers::admin::AdminAnalyticsTimeseriesResponse,
            handlers::admin::AdminAnalyticsTimeseriesPoint,
            handlers::admin::AdminAnalyticsBreakdownResponse,
            handlers::admin::AdminAnalyticsBreakdownEntry,
            handlers::admin::AdminAnalyticsTopConsumersResponse,
            handlers::admin::AdminAnalyticsTopConsumerItem,
            handlers::admin::AdminSystemHealthResponse,
            handlers::admin::AdminSystemSubsystemStatus,
            handlers::admin::AdminBridgeHealthResponse,
            handlers::admin::AdminBridgeEngineHealth,
            handlers::admin::AdminBridgeConfig,
            handlers::admin::AdminHermesBridgeStatus,
            handlers::admin::AdminLlmProxyStatus,
            handlers::admin::AdminObservabilitySummary,
            handlers::admin::AdminObservabilityService,
            handlers::admin::AdminActiveAlert,
            handlers::admin::AdminSkillsEcosystemStatus,
            handlers::admin::AdminSelemeneSkill,
            handlers::admin::AdminSelemeneReportMode,
            handlers::admin::AdminSelemeneAutoresearch,
            handlers::admin::AdminSelemeneVectorize,
            handlers::admin::AdminSelemeneMcp,
            handlers::admin::AdminBridgeProbe,
            handlers::admin::AdminSystemServicesResponse,
            handlers::admin::AdminSystemServiceItem,
            handlers::admin::AdminSystemWorkflowsResponse,
            handlers::admin::AdminSystemWorkflowItem,
            handlers::admin::AdminSystemCacheResponse,
            handlers::admin::AdminAuditEventsResponse,
            handlers::admin::AdminAuditEventItem,
            handlers::admin::AdminAuditEventDetailResponse,
            handlers::admin::AdminAuditActionsResponse,
            handlers::admin::EphemerisChecksumsResponse,
            handlers::admin::AdminBiofieldSessionsResponse,
            handlers::admin::AdminBiofieldSessionItem,
            handlers::admin::AdminSystemEnginesResponse,
            handlers::admin::AdminSystemEngineItem,
            handlers::admin::AdminSystemEngineDetailResponse,
            handlers::admin::AdminSystemWorkflowDetailResponse,
            handlers::admin::AdminSystemWorkflowDetailItem,
            handlers::admin::AdminWitnessDyadExecutionsResponse,
            handlers::admin::AdminWitnessDyadExecutionItem,
            handlers::admin::AdminWitnessDyadExecutionDetailResponse,
            handlers::admin::AdminWitnessDyadAnalyticsResponse,
            handlers::admin::AdminWitnessDyadModeEntry,
            handlers::admin::AdminWitnessDyadTierEntry,
            handlers::admin::AdminReadingsResponse,
            handlers::admin::AdminReadingItem,
            handlers::admin::AdminReadingsEngineBreakdownResponse,
            handlers::auth::RegisterRequest,
            handlers::auth::RegisterResponse,
            handlers::auth::LoginRequest,
            handlers::desktop_auth::DesktopTokenRequest,
            handlers::desktop_auth::DesktopTokenResponse,
            handlers::desktop_auth::DesktopRevokeRequest,
            handlers::auth::LoginResponse,
            handlers::auth::ForgotPasswordRequest,
            handlers::auth::ForgotPasswordResponse,
            handlers::auth::ResetPasswordRequest,
            handlers::auth::ResetPasswordResponse,
            handlers::auth::ChangePasswordRequest,
            handlers::auth::ChangePasswordResponse,
            handlers::biofield::CreateBiofieldSessionRequest,
            handlers::biofield::CloseBiofieldSessionRequest,
            handlers::biofield::ListBiofieldReadingsQuery,
            handlers::biofield::BiofieldSessionResource,
            handlers::biofield::BiofieldQualitySummary,
            handlers::biofield::BiofieldArtifactSummary,
            handlers::biofield::BiofieldCaptureResponse,
            handlers::biofield::BiofieldReprocessResponse,
            handlers::biofield::BiofieldReadingSummary,
            handlers::biofield::ListBiofieldReadingsResponse,
            handlers::biofield::CreateBiofieldBaselineRequest,
            handlers::biofield::BiofieldBaselineSummary,
            handlers::biofield::ListBiofieldBaselinesResponse,
            handlers::biofield::ReprocessBiofieldReadingRequest,
            handlers::biofield::BiofieldReadingDetail,
            handlers::assets::AssetGenerateRequest,
            handlers::assets::AssetGenerateResponse,
            handlers::assets::AssetPass,
            handlers::assets::AssetJobResponse,
            // Rich intake contract types (for report_level, subjects[], normalized_location, relationship_context)
            noesis_core::intake::NormalizedLocation,
            noesis_core::intake::ReportSubjectInput,
            noesis_core::intake::ReportGenerationRequest,
            noesis_core::intake::RelationshipContext,
        )
    ),
    tags(
        (name = "health", description = "Health check and monitoring endpoints"),
        (name = "charts", description = "Vedic chart geometry endpoints"),
        (name = "engines", description = "Single engine calculation endpoints"),
        (name = "workflows", description = "Multi-engine workflow execution endpoints"),
        (name = "users", description = "User profile management endpoints"),
        (name = "admin", description = "Admin session and management surfaces"),
        (name = "auth", description = "Authentication endpoints (register, login, password reset)"),
        (name = "biofield", description = "Biofield capture session and reading endpoints"),
        (name = "assets", description = "Premium asset generation (additive)"),
    ),
    modifiers(&SecurityAddon),
    info(
        title = "Noesis API",
        version = "3.3.1",
        description = "HTTP API for the Tryambakam Noesis consciousness engine platform. Provides endpoints for astrological calculations (Panchanga), numerology, biorhythms, and multi-engine workflows.",
        contact(
            name = "Tryambakam Team",
        )
    ),
)]
struct ApiDoc;

use utoipa::openapi::schema::{SchemaType, Type};
use utoipa::openapi::security::{ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::openapi::{HeaderBuilder, ObjectBuilder, Ref, RefOr, ResponseBuilder};
use utoipa::Modify;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .description(Some("JWT token obtained from authentication endpoint"))
                        .build(),
                ),
            );
            components.add_security_scheme(
                "api_key",
                SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-API-Key"))),
            );
        }

        let integer_header_schema = ObjectBuilder::new()
            .schema_type(SchemaType::Type(Type::Integer))
            .build();

        let rate_limited_response = ResponseBuilder::new()
            .description("Rate limit exceeded")
            .header(
                "X-RateLimit-Limit",
                HeaderBuilder::new()
                    .description(Some("Per-minute quota limit."))
                    .schema(integer_header_schema.clone())
                    .build(),
            )
            .header(
                "X-RateLimit-Remaining",
                HeaderBuilder::new()
                    .description(Some("Remaining requests in current minute window."))
                    .schema(integer_header_schema.clone())
                    .build(),
            )
            .header(
                "X-RateLimit-Reset",
                HeaderBuilder::new()
                    .description(Some("UNIX timestamp when minute window resets."))
                    .schema(integer_header_schema.clone())
                    .build(),
            )
            .header(
                "X-RateLimit-Daily-Remaining",
                HeaderBuilder::new()
                    .description(Some("Remaining requests in current daily window."))
                    .schema(integer_header_schema.clone())
                    .build(),
            )
            .header(
                "X-RateLimit-Daily-Reset",
                HeaderBuilder::new()
                    .description(Some("UNIX timestamp when daily window resets."))
                    .schema(integer_header_schema)
                    .build(),
            )
            .content(
                "application/json",
                utoipa::openapi::ContentBuilder::new()
                    .schema(Some(RefOr::Ref(Ref::from_schema_name("ErrorResponse"))))
                    .build(),
            )
            .build();

        for path_item in openapi.paths.paths.values_mut() {
            let operations = [
                &mut path_item.get,
                &mut path_item.put,
                &mut path_item.post,
                &mut path_item.delete,
                &mut path_item.options,
                &mut path_item.head,
                &mut path_item.patch,
                &mut path_item.trace,
            ];
            for operation in operations {
                let Some(operation) = operation.as_mut() else {
                    continue;
                };
                let is_secured = operation
                    .security
                    .as_ref()
                    .map(|security| !security.is_empty())
                    .unwrap_or(false);

                if !is_secured {
                    continue;
                }

                operation
                    .responses
                    .responses
                    .insert("429".to_string(), RefOr::T(rate_limited_response.clone()));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Application state
// ---------------------------------------------------------------------------

/// Shared application state threaded through all Axum handlers via `State`.
#[derive(Clone)]
pub struct AppState {
    pub orchestrator: Arc<WorkflowOrchestrator>,
    pub bridge_manager: Arc<noesis_bridge::BridgeManager>,
    pub workflow_registry: Option<Arc<WorkflowRegistry>>,
    pub cache: Arc<CacheManager>,
    pub auth: Arc<AuthService>,
    pub metrics: Arc<NoesisMetrics>,
    pub user_repository: Arc<UserRepository>,
    pub admin_repository: Option<Arc<AdminRepository>>,
    pub billing_repository: Option<Arc<BillingRepository>>,
    pub biofield_repository: Option<Arc<BiofieldRepository>>,
    pub readings_repository: Option<Arc<ReadingsRepository>>,
    pub usage_repository: Option<Arc<UsageRepository>>,
    pub startup_time: Instant,
    pub db_available: bool,
    pub cf_access_validator: Option<Arc<crate::cf_access::CfAccessValidator>>,
    pub cf_dev_bypass_token: Option<String>,
    /// SHA256 checksums of ephemeris `.se1` files, keyed by filename.
    /// Computed once at startup from the `data/ephemeris/` directory.
    pub ephemeris_checksums: Arc<HashMap<String, String>>,
}

impl AppState {
    /// Access the bridge manager through the orchestrator abstraction so
    /// handler code does not directly reference the concrete manager type.
    pub fn bridge(&self) -> &Arc<noesis_bridge::BridgeManager> {
        &self.bridge_manager
    }

    /// A native engine is one registered with the orchestrator that the
    /// TypeScript bridge does not serve: the same split `capabilities.rs`
    /// reports as `runtime_kind: native`. Never inferred from `metadata.backend`.
    pub(crate) fn is_native_engine(&self, engine_id: &str) -> bool {
        self.orchestrator.registry().get(engine_id).is_some()
            && !self
                .bridge()
                .engines()
                .iter()
                .any(|engine| engine.engine_id() == engine_id)
    }
}

/// Initialise Swiss Ephemeris once at startup through the shared resolver so
/// the process-global path is the real data directory whichever engine runs
/// first, and log it. Returns the directory to checksum.
fn init_swiss_ephemeris() -> String {
    let _ = EphemerisCalculator::new("");
    let active = noesis_orchestrator::active_ephemeris_path().unwrap_or_default();
    if active.is_empty() {
        tracing::warn!(
            "Swiss Ephemeris data files not found (set SWISS_EPHEMERIS_PATH); \
             engines will use built-in Moshier and report fallback_used"
        );
    } else {
        tracing::info!(path = %active, "Swiss Ephemeris initialised with data files");
    }
    std::env::var("EPHEMERIS_DIR").unwrap_or_else(|_| {
        if active.is_empty() {
            "data/ephemeris".to_string()
        } else {
            active.to_string()
        }
    })
}

/// Compute SHA256 checksums for all `.se1` files in `dir`.
///
/// Returns a map of `filename → hex-encoded SHA256`.  Missing or
/// unreadable files are silently skipped; errors are logged at `warn`
/// level so that a missing ephemeris directory does not prevent startup.
fn compute_ephemeris_checksums(dir: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();

    let read_dir = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            tracing::warn!("Cannot open ephemeris directory '{}': {}", dir, e);
            return map;
        }
    };

    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("se1") {
            continue;
        }

        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!("Failed to read ephemeris file {:?}: {}", path, e);
                continue;
            }
        };

        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let digest = format!("{:x}", hasher.finalize());

        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            map.insert(name.to_string(), digest);
        }
    }

    map
}

pub fn shared_metrics() -> Arc<NoesisMetrics> {
    static SHARED_METRICS: std::sync::OnceLock<Arc<NoesisMetrics>> = std::sync::OnceLock::new();

    SHARED_METRICS
        .get_or_init(|| Arc::new(NoesisMetrics::new().expect("Failed to initialise NoesisMetrics")))
        .clone()
}

// ---------------------------------------------------------------------------
// CORS configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
struct WildcardOriginPattern {
    scheme: String,
    host_suffix: String,
}

fn parse_wildcard_origin_pattern(origin: &str) -> Option<WildcardOriginPattern> {
    let trimmed = origin.trim();
    let (scheme, host_suffix) = trimmed.split_once("://*.")?;

    if scheme.is_empty() || host_suffix.is_empty() {
        return None;
    }

    Some(WildcardOriginPattern {
        scheme: scheme.to_ascii_lowercase(),
        host_suffix: format!(".{}", host_suffix.to_ascii_lowercase()),
    })
}

fn matches_wildcard_origin(origin: &str, pattern: &WildcardOriginPattern) -> bool {
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };

    if !scheme.eq_ignore_ascii_case(&pattern.scheme) {
        return false;
    }

    let host = authority
        .split('/')
        .next()
        .unwrap_or(authority)
        .split(':')
        .next()
        .unwrap_or(authority)
        .trim()
        .to_ascii_lowercase();

    if !host.ends_with(&pattern.host_suffix) {
        return false;
    }

    let prefix = &host[..host.len() - pattern.host_suffix.len()];
    !prefix.is_empty()
}

fn origin_is_allowed(
    origin: &HeaderValue,
    exact_origins: &[HeaderValue],
    wildcard_patterns: &[WildcardOriginPattern],
) -> bool {
    if exact_origins.contains(origin) {
        return true;
    }

    let Ok(origin_str) = origin.to_str() else {
        return false;
    };

    wildcard_patterns
        .iter()
        .any(|pattern| matches_wildcard_origin(origin_str, pattern))
}

/// Create production-ready CORS layer with environment-based origin allowlist.
///
/// # Arguments
/// * `allowed_origins` - List of allowed origins (e.g., ["http://localhost:3000"])
///
/// Configuration:
/// - Methods: GET, POST, PATCH, PUT, DELETE, OPTIONS
/// - Headers: Content-Type, Authorization, X-API-Key, X-Noesis-Clerk
/// - Credentials: true (for cookie/auth workflows)
/// - Max Age: 3600 seconds (1 hour)
fn create_cors_layer(allowed_origins: Vec<String>) -> CorsLayer {
    let wildcard_patterns: Vec<WildcardOriginPattern> = allowed_origins
        .iter()
        .filter_map(|origin| parse_wildcard_origin_pattern(origin))
        .collect();

    let exact_origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter(|origin| parse_wildcard_origin_pattern(origin).is_none())
        .filter_map(|s| {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                trimmed.parse().ok()
            }
        })
        .collect();

    let allow_origin = if wildcard_patterns.is_empty() {
        AllowOrigin::list(exact_origins.clone())
    } else {
        let exact_origins = exact_origins.clone();
        let wildcard_patterns = wildcard_patterns.clone();
        AllowOrigin::predicate(move |origin, _parts| {
            origin_is_allowed(origin, &exact_origins, &wildcard_patterns)
        })
    };

    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            axum::http::HeaderName::from_static("x-api-key"),
            axum::http::HeaderName::from_static("x-noesis-clerk"),
        ])
        .allow_credentials(true)
        .max_age(Duration::from_secs(3600))
}

#[cfg(test)]
mod cors_tests {
    use super::*;

    #[test]
    fn parses_wildcard_origin_pattern() {
        let pattern = parse_wildcard_origin_pattern("https://*.railway.app")
            .expect("wildcard pattern should parse");

        assert_eq!(
            pattern,
            WildcardOriginPattern {
                scheme: "https".to_string(),
                host_suffix: ".railway.app".to_string(),
            }
        );
    }

    #[test]
    fn wildcard_origin_matches_subdomain_only() {
        let pattern = parse_wildcard_origin_pattern("https://*.railway.app")
            .expect("wildcard pattern should parse");

        assert!(matches_wildcard_origin(
            "https://selemene-engine-production.up.railway.app",
            &pattern
        ));
        assert!(!matches_wildcard_origin("https://railway.app", &pattern));
        assert!(!matches_wildcard_origin(
            "http://selemene-engine-production.up.railway.app",
            &pattern
        ));
        assert!(!matches_wildcard_origin(
            "https://railway.app.evil.com",
            &pattern
        ));
    }

    #[test]
    fn origin_allowlist_supports_exact_and_wildcard_matches() {
        let exact_origins = vec!["http://localhost:5173"
            .parse::<HeaderValue>()
            .expect("localhost origin should parse")];
        let wildcard_patterns = vec![parse_wildcard_origin_pattern("https://*.railway.app")
            .expect("wildcard pattern should parse")];

        assert!(origin_is_allowed(
            &"http://localhost:5173"
                .parse::<HeaderValue>()
                .expect("localhost origin should parse"),
            &exact_origins,
            &wildcard_patterns,
        ));
        assert!(origin_is_allowed(
            &"https://selemene-engine-production.up.railway.app"
                .parse::<HeaderValue>()
                .expect("preview origin should parse"),
            &exact_origins,
            &wildcard_patterns,
        ));
        assert!(!origin_is_allowed(
            &"https://evil.com"
                .parse::<HeaderValue>()
                .expect("origin should parse"),
            &exact_origins,
            &wildcard_patterns,
        ));
    }
}

// ---------------------------------------------------------------------------
// Router construction
// ---------------------------------------------------------------------------

/// Build the Axum router with all API routes and middleware.
///
/// # Arguments
/// * `state` - Application state with orchestrator, cache, auth, metrics
/// * `config` - API configuration with CORS, rate limiting, etc.
pub fn create_router(state: AppState, config: &ApiConfig) -> Router {
    // Create rate limiter with config values
    let rate_limiter = Arc::new(middleware::RateLimiter::new_with_config(
        config.rate_limit_requests,
        config.rate_limit_window_secs,
        config.redis_url.as_deref(),
    ));

    let auth_routes = Router::new()
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login", post(handlers::auth::login))
        .route(
            "/auth/forgot-password",
            post(handlers::auth::forgot_password),
        )
        .route("/auth/reset-password", post(handlers::auth::reset_password))
        .route(
            "/living-readings/:reading_id/invitation",
            get(handlers::living_reading_invites::resolve_invitation),
        );

    // Public desktop sign-in endpoints: authenticated by PKCE code or refresh
    // token rather than a session, so they sit outside auth_middleware but are
    // rate limited by IP.
    let desktop_token_routes = Router::new()
        .route("/sessions/token", post(handlers::sessions::token))
        .route("/sessions/revoke", post(handlers::sessions::revoke))
        .route(
            "/account/email-links/complete",
            post(handlers::shared_identity::complete_email_link),
        )
        .route(
            "/account/email-links/begin",
            get(handlers::shared_identity::email_begin_page).post(handlers::shared_identity::bind_email_browser),
        )
        .route(
            "/account/email-links/verify",
            get(handlers::shared_identity::verify_email_link),
        )
        .route("/desktop/token", post(handlers::desktop_auth::token))
        .route("/desktop/revoke", post(handlers::desktop_auth::revoke))
        .layer(axum_middleware::from_fn_with_state(
            rate_limiter.clone(),
            middleware::rate_limit_middleware,
        ));

    let api_v1 = Router::new()
        .route("/subjects/:id/witness", get(handlers::witness_catalog::catalog).post(handlers::witness_catalog::publish))
        .route("/subjects/:id/witness/requests", get(handlers::witness_requests::status).post(handlers::witness_requests::enqueue))
        .route("/witness/requests/claim", post(handlers::witness_requests::claim))
        .route("/witness/requests/:id/start", post(handlers::witness_requests::start))
        .route("/witness/requests/:id/hold", post(handlers::witness_requests::hold))
        .route(
            "/auth/change-password",
            post(handlers::auth::change_password),
        )
        .route("/auth/logout", post(handlers::auth::logout))
        // Desktop sign-in starts here in the browser; requires a Cloudflare Access identity.
        .route("/desktop/authorize", get(handlers::desktop_auth::authorize))
        .route("/sessions/authorize", get(handlers::sessions::authorize))
        .route(
            "/users/me/context",
            get(handlers::shared_identity::context)
                .patch(handlers::shared_identity::update_context),
        )
        .route(
            "/subjects/:id/profile",
            get(handlers::shared_identity::profile)
                .patch(handlers::shared_identity::update_profile),
        )
        .route(
            "/subjects/:id/engines/:engine/calculate",
            post(handlers::shared_identity::calculate),
        )
        .route(
            "/subjects/:id/readings",
            get(handlers::shared_identity::readings),
        )
        .route(
            "/subjects/:id/readings/:reading",
            get(handlers::shared_identity::reading),
        )
        .route(
            "/account/enrollments",
            post(handlers::shared_identity::create_enrollment)
                .get(handlers::shared_identity::pending_enrollments),
        )
        .route(
            "/account/enrollments/preview",
            post(handlers::shared_identity::preview_enrollment),
        )
        .route(
            "/account/enrollments/claim",
            post(handlers::shared_identity::claim_enrollment),
        )
        .route("/account/sharing", get(handlers::shared_identity::sharing))
        .route(
            "/account/enrollments/:id/sharing",
            post(handlers::shared_identity::accept_enrollment_sharing),
        )
        .route(
            "/account/enrollments/:id/confirm",
            post(handlers::shared_identity::confirm_enrollment),
        )
        .route(
            "/account/enrollments/:id",
            axum::routing::delete(handlers::shared_identity::revoke_enrollment),
        )
        .route(
            "/account/email-links",
            post(handlers::shared_identity::start_email_link),
        )
        .route(
            "/users/me",
            get(handlers::users::get_me).patch(handlers::users::update_me),
        )
        .route("/users/me/usage", get(handlers::users::get_my_usage))
        .route(
            "/billing/checkout",
            post(handlers::billing::create_checkout_session),
        )
        .route("/billing/balance", get(handlers::billing::get_balance))
        .route(
            "/billing/portal",
            post(handlers::billing::create_portal_session),
        )
        .route(
            "/biofield/sessions",
            post(handlers::biofield::create_session),
        )
        .route(
            "/biofield/sessions/:session_id/close",
            post(handlers::biofield::close_session),
        )
        .route(
            "/biofield/sessions/:session_id",
            get(handlers::biofield::get_session),
        )
        .route(
            "/biofield/sessions/:session_id/captures",
            post(handlers::biofield::create_capture),
        )
        .route("/biofield/readings", get(handlers::biofield::list_readings))
        .route(
            "/biofield/readings/:reading_id",
            get(handlers::biofield::get_reading),
        )
        .route(
            "/biofield/readings/:reading_id/reprocess",
            post(handlers::biofield::reprocess_reading),
        )
        .route(
            "/biofield/baselines",
            get(handlers::biofield::list_baselines).post(handlers::biofield::create_baseline),
        )
        .route("/biofield/exports", post(handlers::biofield::create_export))
        .route("/admin/session", get(handlers::admin::get_session))
        .route("/admin/users", get(handlers::admin::list_users))
        .route(
            "/admin/users/:user_id/state",
            patch(handlers::admin::update_user_state),
        )
        .route(
            "/admin/users/:user_id/tier",
            patch(handlers::admin::update_user_tier),
        )
        .route(
            "/admin/users/:user_id/roles",
            put(handlers::admin::update_user_roles),
        )
        .route("/admin/api-key-tiers", get(handlers::admin::api_key_tiers))
        .route(
            "/admin/api-keys",
            get(handlers::admin::list_api_keys).post(handlers::admin::create_api_key),
        )
        .route(
            "/admin/api-keys/:key_id",
            delete(handlers::admin::delete_api_key),
        )
        .route(
            "/admin/api-keys/:key_id/revoke",
            post(handlers::admin::revoke_api_key),
        )
        .route(
            "/admin/api-keys/:key_id/rotate",
            post(handlers::admin::rotate_api_key),
        )
        .route(
            "/admin/history-sync/users",
            get(handlers::admin::history_sync_users),
        )
        .route(
            "/admin/history-sync/devices",
            get(handlers::admin::history_sync_devices),
        )
        .route(
            "/admin/history-sync/events",
            get(handlers::admin::history_sync_events),
        )
        .route("/admin/usage/summary", get(handlers::admin::usage_summary))
        .route(
            "/admin/analytics/summary",
            get(handlers::admin::analytics_summary),
        )
        .route(
            "/admin/analytics/usage-timeseries",
            get(handlers::admin::analytics_timeseries),
        )
        .route(
            "/admin/analytics/usage-breakdown",
            get(handlers::admin::analytics_breakdown),
        )
        .route(
            "/admin/analytics/top-consumers",
            get(handlers::admin::analytics_top_consumers),
        )
        .route("/admin/system/health", get(handlers::admin::system_health))
        .route(
            "/admin/system/services",
            get(handlers::admin::system_services),
        )
        .route(
            "/admin/system/workflows",
            get(handlers::admin::system_workflows),
        )
        .route("/admin/system/cache", get(handlers::admin::system_cache))
        .route("/admin/bridge/health", get(handlers::admin::bridge_health))
        .route(
            "/admin/engines/capabilities",
            get(handlers::admin::engine_capabilities),
        )
        .route(
            "/admin/bridge/sidecar",
            get(handlers::admin::sidecar_detail),
        )
        .route(
            "/admin/bridge/hermes/status",
            get(handlers::admin::hermes_bridge_status),
        )
        .route(
            "/admin/bridge/llm-proxy/status",
            get(handlers::admin::llm_proxy_status),
        )
        .route(
            "/admin/observability/summary",
            get(handlers::admin::observability_summary),
        )
        .route(
            "/admin/skills/status",
            get(handlers::admin::skills_ecosystem_status),
        )
        .route(
            "/admin/system/engines",
            get(handlers::admin::list_engines_admin),
        )
        .route(
            "/admin/system/engines/:engine_id",
            get(handlers::admin::get_engine_admin),
        )
        .route(
            "/admin/system/workflows/:workflow_id/detail",
            get(handlers::admin::get_workflow_admin),
        )
        .route(
            "/admin/biofield/sessions",
            get(handlers::admin::list_biofield_sessions),
        )
        .route(
            "/admin/biofield/sessions/:session_id",
            get(handlers::admin::get_biofield_session),
        )
        .route(
            "/admin/ephemeris/checksums",
            get(handlers::admin::ephemeris_checksums),
        )
        .route(
            "/admin/audit-events",
            get(handlers::admin::list_audit_events),
        )
        .route(
            "/admin/audit-events/actions",
            get(handlers::admin::list_audit_actions),
        )
        .route(
            "/admin/audit-events/:event_id",
            get(handlers::admin::get_audit_event),
        )
        // Admin billing dashboard endpoints (read-only except cancel/trigger).
        .route(
            "/admin/billing/overview",
            get(handlers::admin_billing::overview),
        )
        .route(
            "/admin/billing/subscriptions",
            get(handlers::admin_billing::list_subscriptions),
        )
        .route(
            "/admin/billing/subscriptions/:id",
            get(handlers::admin_billing::get_subscription),
        )
        .route(
            "/admin/billing/subscriptions/:id/cancel",
            post(handlers::admin_billing::cancel_subscription),
        )
        .route(
            "/admin/billing/webhook-events",
            get(handlers::admin_billing::list_webhook_events),
        )
        .route(
            "/admin/billing/reconcile/drift",
            get(handlers::admin_billing::reconcile_drift),
        )
        .route(
            "/admin/billing/reconcile/run",
            post(handlers::admin_billing::reconcile_trigger),
        )
        .route(
            "/admin/billing/plans",
            get(handlers::admin_billing::list_plans),
        )
        .route(
            "/admin/billing/control",
            get(handlers::admin_billing::control).put(handlers::admin_billing::update_control),
        )
        .route(
            "/admin/witness-dyad/executions",
            get(handlers::admin::list_witness_dyad_executions),
        )
        .route(
            "/admin/witness-dyad/executions/:execution_id",
            get(handlers::admin::get_witness_dyad_execution),
        )
        .route(
            "/admin/witness-dyad/analytics",
            get(handlers::admin::witness_dyad_analytics),
        )
        .route(
            "/admin/living-readings",
            get(handlers::admin::list_living_readings),
        )
        .route(
            "/admin/living-readings/:reading_id",
            get(handlers::admin::get_living_reading),
        )
        .route(
            "/admin/living-readings/:reading_id/invitations",
            get(handlers::admin::list_living_reading_invitations)
                .post(handlers::admin::create_living_reading_invitation),
        )
        .route(
            "/admin/living-readings/:reading_id/invitations/:invitation_id/revoke",
            post(handlers::admin::revoke_living_reading_invitation),
        )
        .route("/admin/readings", get(handlers::admin::list_all_readings))
        .route(
            "/admin/readings/engine-breakdown",
            get(handlers::admin::readings_engine_breakdown),
        )
        .route("/status", get(status_handler))
        .route("/charts/vedic", post(vedic_chart_handler))
        .route("/charts/vedic-lineage", post(vedic_lineage_handler))
        .route("/engines", get(list_engines_handler))
        .route("/engines/capabilities", get(engine_capabilities_handler))
        .route("/engines/:engine_id/calculate", post(calculate_handler))
        .route(
            "/engines/face-reading/upload",
            post(face_reading_upload_handler),
        )
        .route("/engines/:engine_id/validate", post(validate_handler))
        .route("/engines/:engine_id/info", get(engine_info_handler))
        .route("/workflows", get(list_workflows_handler))
        .route(
            "/workflows/:workflow_id",
            get(workflow_info_handler).post(workflow_execute_handler),
        )
        .route(
            "/workflows/:workflow_id/execute",
            post(workflow_execute_handler),
        )
        .route("/workflows/:workflow_id/info", get(workflow_info_handler))
        .route("/witness/interpret", post(handlers::witness::interpret))
        // Daily field: the day's engines and witness dyad, stored in readings
        .route("/daily", get(handlers::daily::get_daily))
        .route("/daily/refresh", post(handlers::daily::refresh_daily))
        .route("/readings", get(list_readings_handler))
        .route("/readings/stats", get(readings_stats_handler))
        .route("/readings/:reading_id", get(get_reading_handler))
        // OpenClaw onboarding routes
        .route(
            "/onboarding/invite",
            post(handlers::onboarding::create_invite),
        )
        .route(
            "/onboarding/invites",
            get(handlers::onboarding::list_invites),
        )
        .route(
            "/onboarding/:code/openclaw.txt",
            get(handlers::onboarding::get_onboarding),
        )
        // Additive premium asset surface (witness-pipeline backed)
        .route("/assets/generate", post(handlers::assets::generate))
        .route("/assets/jobs", post(handlers::assets::start_job))
        .route("/assets/jobs/:job_id", get(handlers::assets::get_job))
        // Layers are applied bottom-to-top, so rate_limit runs AFTER auth
        .layer(axum_middleware::from_fn_with_state(
            rate_limiter.clone(),
            middleware::rate_limit_middleware,
        ))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth_middleware,
        ))
        .merge(auth_routes)
        .merge(desktop_token_routes)
        .merge(
            Router::new()
                .route(
                    "/private-objects/:store/*key",
                    get(handlers::private_objects::get_object)
                        .put(handlers::private_objects::put_object)
                        .delete(handlers::private_objects::delete_object),
                )
                .layer(DefaultBodyLimit::max(32 * 1024 * 1024)),
        );
    // NOTE: auth_routes (register, login, forgot-password, reset-password) are
    // intentionally merged AFTER the auth_middleware layer above, which means they are
    // NOT covered by that middleware. This is correct — they are public endpoints.
    // Do NOT move auth_routes inside the layer block or they will be gated behind auth.

    // Legacy endpoints for backward compatibility with old Selemene API
    // Rate limited by IP (no auth required, but protected against abuse)
    let legacy = Router::new()
        .route("/panchanga/calculate", post(legacy_panchanga_handler))
        .route("/ghati/current", get(legacy_ghati_current_handler))
        .layer(axum_middleware::from_fn_with_state(
            rate_limiter.clone(),
            middleware::rate_limit_middleware,
        ));

    // Internal endpoints. Auth is by shared secret in X-Forward-Secret or
    // x-internal-key, NOT JWT. These secrets are enforced in middleware so
    // the check runs before body deserialization.
    let internal_routes = Router::new()
        .route(
            "/billing/events",
            post(handlers::billing::events_forward).layer(axum_middleware::from_fn(
                middleware::billing_forward_secret_middleware,
            )),
        )
        .layer(axum_middleware::from_fn_with_state(
            rate_limiter,
            middleware::rate_limit_middleware,
        ));

    // Start with a base router. Swagger UI is gated behind ENABLE_SWAGGER_UI=true
    // to avoid exposing all admin endpoint schemas to anonymous clients in production.
    let mut base = Router::new();
    if std::env::var("ENABLE_SWAGGER_UI").as_deref() == Ok("true") {
        base = base.merge(SwaggerUi::new("/api/docs").url("/api/openapi.json", ApiDoc::openapi()));
    }

    // Now add stateful routes
    let dependency_health_config = Arc::new(DependencyHealthConfig::from_env());

    base.route("/health", get(health_handler))
        .route("/health/live", get(health_handler)) // Kubernetes liveness probe
        .route("/health/ready", get(readiness_handler)) // Kubernetes readiness probe
        .route(
            "/health/dependencies",
            get(dependency_health_handler).layer(Extension(dependency_health_config)),
        )
        .route("/ready", get(readiness_handler))
        .route("/metrics", get(metrics_handler))
        .nest("/api/v1", api_v1)
        .nest("/api/legacy", legacy)
        .nest("/internal", internal_routes)
        .layer(axum_middleware::from_fn(
            middleware::request_logging_middleware,
        ))
        .layer(SentryHttpLayer::with_transaction())
        .layer(NewSentryLayer::new_from_top())
        .layer(TraceLayer::new_for_http())
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024)) // 2 MB max body size
        .layer(create_cors_layer(config.allowed_origins.clone()))
        .with_state(state)
}

// ---------------------------------------------------------------------------
// Response types
// ---------------------------------------------------------------------------

#[derive(Serialize, ToSchema)]
struct HealthResponse {
    status: String,
    version: String,
    uptime_seconds: u64,
    engines_loaded: usize,
    workflows_loaded: usize,
}

#[derive(Serialize, ToSchema)]
struct ReadinessResponse {
    redis: String,
    postgres: String,
    orchestrator: String,
    bridge_status: String,
    bridge_engines: Vec<BridgeEngineStatus>,
    bridge_failed_engines: Vec<String>,
    overall_status: String,
}

#[derive(Serialize, ToSchema)]
struct BridgeEngineStatus {
    engine_id: String,
    healthy: bool,
    detail: String,
    latency_ms: u64,
}

#[derive(Clone)]
struct DependencyHealthConfig {
    biofield_url: String,
    biofield_timeout: Duration,
    face_url: String,
    face_timeout: Duration,
    face_disabled: bool,
    configured_providers: Vec<String>,
}

fn configured_provider_ids(values: [(&str, Option<String>); 3]) -> Vec<String> {
    values
        .into_iter()
        .filter_map(|(id, value)| {
            value
                .filter(|token| !token.trim().is_empty())
                .map(|_| id.to_string())
        })
        .collect()
}

impl DependencyHealthConfig {
    fn from_env() -> Self {
        fn bounded_timeout(env_name: &str, fallback_ms: u64) -> Duration {
            let requested = std::env::var(env_name)
                .ok()
                .and_then(|value| value.trim().parse::<u64>().ok())
                .unwrap_or(fallback_ms);
            Duration::from_millis(requested.clamp(1, 500))
        }

        let configured_providers = configured_provider_ids([
            ("nvidia", std::env::var("NVIDIA_API_KEY").ok()),
            ("nano-banana", std::env::var("RUNCOMFY_TOKEN").ok()),
            ("kimi", std::env::var("KIMI_API_KEY").ok()),
        ]);

        Self {
            biofield_url: std::env::var("PYTHON_BIOFIELD_URL")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| config::DEFAULT_PYTHON_BIOFIELD_URL.to_string()),
            biofield_timeout: bounded_timeout("PYTHON_BIOFIELD_TIMEOUT_MS", 500),
            face_url: std::env::var("SELEMENE_FACE_CV_URL")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| "http://127.0.0.1:8001".to_string()),
            face_timeout: bounded_timeout("SELEMENE_FACE_CV_TIMEOUT_MS", 500),
            face_disabled: std::env::var("SELEMENE_FACE_CV_DISABLED")
                .ok()
                .is_some_and(|value| matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES")),
            configured_providers,
        }
    }
}

/// Deliberately small, allowlisted dependency entry. URLs, versions, errors,
/// credentials, and transport details never cross this response boundary.
#[derive(Debug, Clone, Serialize, ToSchema)]
struct DependencyHealthEntry {
    id: String,
    status: String,
    reason: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
struct DependencyHealthResponse {
    status: String,
    engines: Vec<DependencyHealthEntry>,
    sidecars: Vec<DependencyHealthEntry>,
    providers: Vec<DependencyHealthEntry>,
}

#[derive(Serialize, ToSchema)]
struct StatusResponse {
    engines: Vec<String>,
    workflows: Vec<WorkflowSummary>,
}

#[derive(Serialize, ToSchema)]
struct WorkflowSummary {
    id: String,
    name: String,
    description: String,
    engine_count: usize,
}

#[derive(Serialize, ToSchema)]
struct EngineInfoResponse {
    input_guidance: serde_json::Value,
    engine_id: String,
    engine_name: String,
    required_phase: u8,
}

#[derive(Serialize, ToSchema)]
struct EngineListResponse {
    engines: Vec<String>,
}

#[derive(Serialize, ToSchema)]
struct WorkflowListResponse {
    workflows: Vec<WorkflowSummary>,
}

#[derive(Serialize, ToSchema)]
struct WorkflowInfoResponse {
    id: String,
    name: String,
    description: String,
    engine_ids: Vec<String>,
}

#[derive(Serialize)]
struct VedicChartBundleResponse {
    d1: serde_json::Value,
    d9: serde_json::Value,
}

#[derive(Serialize, ToSchema)]
struct VedicChartBundleResponseSchema {
    #[schema(value_type = Object)]
    d1: serde_json::Value,
    #[schema(value_type = Object)]
    d9: serde_json::Value,
}

#[derive(Deserialize)]
struct VedicLineageRequest {
    subjects: Vec<noesis_vedic_api::lineage::LineageSubjectInput>,
}

#[derive(Serialize, ToSchema)]
struct VedicLineageRequestSchema {
    /// One or two subjects carrying derived sidereal longitudes only (zero raw birth data).
    #[schema(value_type = Vec<Object>)]
    subjects: Vec<serde_json::Value>,
}

#[derive(Serialize, ToSchema)]
struct VedicLineageResponseSchema {
    schema: String,
    source: String,
    default_karaka_scheme: String,
    #[schema(value_type = Object)]
    dig_vs_kala_chakra: serde_json::Value,
    #[schema(value_type = Vec<Object>)]
    profiles: Vec<serde_json::Value>,
    #[schema(value_type = Option<Object>)]
    kala_chakra_synastry: Option<serde_json::Value>,
    #[schema(value_type = Option<Vec<Object>>)]
    cross_chart_arudhas: Option<Vec<serde_json::Value>>,
    #[schema(value_type = Object)]
    longevity_selector: serde_json::Value,
    #[schema(value_type = Object)]
    policy: serde_json::Value,
    #[schema(value_type = Vec<Object>)]
    citations: Vec<serde_json::Value>,
}

#[derive(Serialize, ToSchema)]
pub(crate) struct ApiEngineOutputResponse {
    #[serde(flatten)]
    output: EngineOutput,
    contract_version: String,
    envelope_version: String,
    witness_prompts: Vec<ApiWitnessPrompt>,
    calculated_at: String,
    processing_time_ms: f64,
    #[schema(inline)]
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: Option<noesis_core::contract::Provenance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generated_image: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    generated_audio: Option<Value>,
}

/// API-boundary input compatible with the merged engine SDK while retaining
/// the legacy Rust `options` envelope. Canonical SDK fields are normalized
/// once into `EngineInput::options` before dispatch.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
struct ApiEngineInput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(pattern = "^v1$")]
    contract_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    consciousness_level: Option<u8>,
    #[serde(default)]
    parameters: Option<HashMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seed: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    question: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(inline)]
    image_data: Option<noesis_core::contract::ImageData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(inline)]
    audio_ref: Option<noesis_core::contract::AudioReference>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(inline)]
    consent: Option<noesis_core::contract::Consent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(inline)]
    quality: Option<noesis_core::contract::Quality>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    birth_data: Option<noesis_core::BirthData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    current_time: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    location: Option<Coordinates>,
    #[serde(default, skip_serializing_if = "is_standard_precision")]
    precision: Precision,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    options: HashMap<String, Value>,
}

fn is_standard_precision(precision: &Precision) -> bool {
    *precision == Precision::Standard
}

impl ApiEngineInput {
    fn validate_contract_version(&self) -> Result<(), EngineError> {
        if let Some(version) = self.contract_version.as_deref() {
            if version != noesis_core::contract::CONTRACT_VERSION {
                return Err(EngineError::ValidationError(format!(
                    "unsupported contract_version {version}; expected {}",
                    noesis_core::contract::CONTRACT_VERSION
                )));
            }
            let consciousness_level = self.consciousness_level.ok_or_else(|| {
                EngineError::ValidationError(
                    "canonical v1 requests require consciousness_level".to_string(),
                )
            })?;
            if consciousness_level > 5 {
                return Err(EngineError::ValidationError(
                    "consciousness_level must be between 0 and 5".to_string(),
                ));
            }
            if self.parameters.is_none() {
                return Err(EngineError::ValidationError(
                    "canonical v1 requests require parameters".to_string(),
                ));
            }
            self.validate_canonical_fields()?;
        }
        Ok(())
    }

    fn validate_canonical_fields(&self) -> Result<(), EngineError> {
        if let Some(birth_data) = &self.birth_data {
            chrono::NaiveDate::parse_from_str(&birth_data.date, "%Y-%m-%d").map_err(|_| {
                EngineError::ValidationError(
                    "birth_data.date must be a valid YYYY-MM-DD date".to_string(),
                )
            })?;
        }
        if let Some(location) = &self.location {
            if !(-90.0..=90.0).contains(&location.latitude)
                || !(-180.0..=180.0).contains(&location.longitude)
            {
                return Err(EngineError::ValidationError(
                    "location coordinates are outside canonical bounds".to_string(),
                ));
            }
        }
        if let Some(consent) = &self.consent {
            validate_contract_consent(consent, "consent")?;
        }
        if let Some(image) = &self.image_data {
            if image.b64.as_deref().is_none_or(str::is_empty)
                && image.reference.as_deref().is_none_or(str::is_empty)
            {
                return Err(EngineError::ValidationError(
                    "image_data requires nonempty b64 or reference".to_string(),
                ));
            }
            if image.mime_type.as_deref().is_some_and(str::is_empty) {
                return Err(EngineError::ValidationError(
                    "image_data.mime_type cannot be empty".to_string(),
                ));
            }
            if let Some(consent) = &image.consent {
                validate_contract_consent(consent, "image_data.consent")?;
            }
        }
        if let Some(audio) = &self.audio_ref {
            if audio.reference.is_empty() {
                return Err(EngineError::ValidationError(
                    "audio_ref.reference cannot be empty".to_string(),
                ));
            }
            if let Some(consent) = &audio.consent {
                validate_contract_consent(consent, "audio_ref.consent")?;
            }
        }
        if let Some(quality) = &self.quality {
            let bounded = |value: f64| value.is_finite() && (0.0..=1.0).contains(&value);
            if quality.score.is_some_and(|value| !bounded(value))
                || quality.min_coherence.is_some_and(|value| !bounded(value))
                || quality
                    .scores
                    .as_ref()
                    .is_some_and(|scores| scores.values().any(|value| !bounded(*value)))
            {
                return Err(EngineError::ValidationError(
                    "quality scores must be finite values between 0 and 1".to_string(),
                ));
            }
        }
        Ok(())
    }

    fn normalize(self) -> EngineInput {
        let mut options = self.options;

        // The merged SDK's canonical parameter map wins over duplicate legacy
        // option keys. Top-level transport/media fields win over both.
        if let Some(parameters) = self.parameters {
            options.extend(parameters);
        }
        if let Some(value) = self.consciousness_level {
            options.insert("consciousness_level".to_string(), Value::from(value));
        }
        if let Some(value) = self.seed {
            options.insert("seed".to_string(), Value::from(value));
        }
        if let Some(value) = self.question {
            options.insert("question".to_string(), Value::from(value));
        }
        if let Some(value) = self.image_data {
            options.insert(
                "image_data".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.audio_ref {
            options.insert(
                "audio_ref".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.consent {
            options.insert(
                "consent".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }
        if let Some(value) = self.quality {
            options.insert(
                "quality".to_string(),
                serde_json::to_value(value).unwrap_or_default(),
            );
        }

        EngineInput {
            birth_data: self.birth_data,
            current_time: self.current_time.unwrap_or_else(chrono::Utc::now),
            location: self.location,
            precision: self.precision,
            options,
        }
    }
}

fn validate_contract_consent(
    consent: &noesis_core::contract::Consent,
    field: &str,
) -> Result<(), EngineError> {
    if consent.scopes.is_empty()
        || consent.scopes.iter().any(String::is_empty)
        || consent
            .scopes
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != consent.scopes.len()
        || consent.token.as_deref().is_some_and(str::is_empty)
    {
        return Err(EngineError::ValidationError(format!(
            "{field} must contain unique nonempty scopes and a nonempty token when present"
        )));
    }
    Ok(())
}

/// Remove the bridge's reserved contract-v1 provenance block from an engine
/// output's `result` and parse it. Engine-owned `result["provenance"]` data is
/// left untouched. An unparseable block is still removed (it must never leak
/// into responses or persisted readings) and logged; `None` is returned.
fn take_contract_provenance(
    output: &mut EngineOutput,
) -> Option<noesis_core::contract::Provenance> {
    let raw = output
        .result
        .as_object_mut()
        .and_then(|o| o.remove(noesis_bridge::CONTRACT_PROVENANCE_KEY))?;
    match serde_json::from_value(raw) {
        Ok(provenance) => Some(provenance),
        Err(e) => {
            tracing::warn!(
                engine_id = %output.engine_id,
                error = %e,
                "sidecar provenance block failed contract-v1 parse; dropping it"
            );
            None
        }
    }
}

/// Remove the bridge's reserved `witness_prompts` list from an engine
/// output's `result` and parse it (GH #1411). Like the provenance block, an
/// unparseable list is still removed so it never leaks, and `None` is returned.
fn take_contract_witness_prompts(
    output: &mut EngineOutput,
) -> Option<Vec<noesis_core::contract::WitnessPrompt>> {
    let raw = output
        .result
        .as_object_mut()
        .and_then(|o| o.remove(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY))?;
    match serde_json::from_value(raw) {
        Ok(prompts) => Some(prompts),
        Err(e) => {
            tracing::warn!(
                engine_id = %output.engine_id,
                error = %e,
                "sidecar witness_prompts failed contract-v1 parse; dropping them"
            );
            None
        }
    }
}

/// Contract-v1 provenance for a native engine, derived from the metadata the
/// engine itself filled in (`fallback_used` and `provider_id` are set
/// explicitly at every native construction site). `confidence` is omitted
/// until an engine computes one.
fn native_contract_provenance(
    metadata: &noesis_core::CalculationMetadata,
) -> noesis_core::contract::Provenance {
    noesis_core::contract::Provenance {
        runtime_kind: noesis_core::contract::RuntimeKind::Native,
        implementation_version: metadata.engine_version.clone(),
        cached: metadata.cached,
        fallback_used: metadata.fallback_used,
        backend_id: Some(metadata.backend.clone()).filter(|backend| !backend.is_empty()),
        provider_id: metadata.provider_id.clone(),
        confidence: None,
    }
}

/// Envelope provenance for one engine output: the bridge block lifted from
/// `result` when present, else a block derived from metadata for native
/// engines. A bridge engine whose block was malformed gets none (the block is
/// still stripped), never a derived substitute.
fn envelope_contract_provenance(
    output: &mut EngineOutput,
    is_native: bool,
) -> Option<noesis_core::contract::Provenance> {
    let lifted = take_contract_provenance(output);
    lifted.or_else(|| is_native.then(|| native_contract_provenance(&output.metadata)))
}

/// Strip the reserved provenance key from every engine output in a workflow
/// result so it reaches neither workflow responses nor persisted readings, and
/// return each engine's envelope provenance for the response.
fn strip_workflow_contract_provenance(
    workflow: &mut WorkflowResult,
    is_native: impl Fn(&str) -> bool,
) -> HashMap<String, noesis_core::contract::Provenance> {
    workflow
        .engine_outputs
        .iter_mut()
        .filter_map(|(engine_id, output)| {
            let native = is_native(engine_id.as_str());
            envelope_contract_provenance(output, native)
                .map(|provenance| (engine_id.clone(), provenance))
        })
        .collect()
}

impl ApiEngineOutputResponse {
    /// Build the calculate envelope. `is_native` must come from
    /// [`AppState::is_native_engine`].
    pub(crate) fn from_engine_output(mut output: EngineOutput, is_native: bool) -> Self {
        let provenance = envelope_contract_provenance(&mut output, is_native);
        let generated_image = output.result.get("generated_image").cloned();
        let generated_audio = output.result.get("generated_audio").cloned();
        // The full list (with context and themes) when the engine supplied one;
        // otherwise the single `witness_prompt`, as before (GH #1411).
        let witness_prompts = match take_contract_witness_prompts(&mut output) {
            Some(prompts) if !prompts.is_empty() => prompts
                .into_iter()
                .map(|p| ApiWitnessPrompt {
                    prompt: p.prompt,
                    context: p.context,
                    themes: p.themes.unwrap_or_default(),
                })
                .collect(),
            _ => vec![ApiWitnessPrompt {
                prompt: output.witness_prompt.clone(),
                context: None,
                themes: Vec::new(),
            }],
        };
        let calculated_at = output.metadata.timestamp.to_rfc3339();
        let processing_time_ms = output.metadata.calculation_time_ms;

        Self {
            output,
            contract_version: noesis_core::contract::CONTRACT_VERSION.to_string(),
            envelope_version: "1".to_string(),
            witness_prompts,
            calculated_at,
            processing_time_ms,
            provenance,
            generated_image,
            generated_audio,
        }
    }
}

impl ApiEngineOutputResponse {
    /// The `result_data` stored for this reading: the engine output with the
    /// envelope's contract-v1 `provenance` block (when it has one) as a
    /// top-level sibling of `result`, as on the wire, so the reading can be
    /// audited later; bridge fields such as `confidence` exist nowhere else.
    /// The reserved scaffolding keys were already lifted out of `result` by
    /// [`Self::from_engine_output`]. Older readings carry no block and are
    /// never given one.
    fn reading_result_data(&self) -> Value {
        let mut data = serde_json::to_value(&self.output).unwrap_or_default();
        if let (Some(object), Some(provenance)) = (data.as_object_mut(), &self.provenance) {
            object.insert(
                "provenance".to_string(),
                serde_json::to_value(provenance).unwrap_or_default(),
            );
        }
        data
    }
}

/// The `result_data` stored for a workflow reading: each entry of
/// `engine_outputs` carries its engine's envelope provenance beside `result`,
/// as [`ApiEngineOutputResponse::reading_result_data`] does. `provenance` comes from
/// [`strip_workflow_contract_provenance`].
fn workflow_reading_result_data(
    workflow: &WorkflowResult,
    provenance: &HashMap<String, noesis_core::contract::Provenance>,
) -> Value {
    let mut data = serde_json::to_value(workflow).unwrap_or_default();
    if let Some(outputs) = data
        .get_mut("engine_outputs")
        .and_then(Value::as_object_mut)
    {
        for (engine_id, block) in provenance {
            if let Some(output) = outputs.get_mut(engine_id).and_then(Value::as_object_mut) {
                output.insert(
                    "provenance".to_string(),
                    serde_json::to_value(block).unwrap_or_default(),
                );
            }
        }
    }
    data
}

#[derive(Serialize, ToSchema)]
struct ApiWitnessPrompt {
    prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<String>,
    themes: Vec<String>,
}

#[derive(Serialize, ToSchema)]
struct ApiWorkflowResultResponse {
    #[serde(flatten)]
    workflow: WorkflowResult,
    engine_results: HashMap<String, ApiWorkflowEngineResult>,
}

/// One engine's output inside a workflow response, carrying the same
/// contract-v1 `provenance` block the single-engine envelope does.
#[derive(Serialize, ToSchema)]
struct ApiWorkflowEngineResult {
    #[serde(flatten)]
    output: EngineOutput,
    #[schema(inline)]
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: Option<noesis_core::contract::Provenance>,
}

impl ApiWorkflowResultResponse {
    /// `provenance` comes from [`strip_workflow_contract_provenance`].
    fn new(
        workflow: WorkflowResult,
        mut provenance: HashMap<String, noesis_core::contract::Provenance>,
    ) -> Self {
        let engine_results = workflow
            .engine_outputs
            .iter()
            .map(|(engine_id, output)| {
                let result = ApiWorkflowEngineResult {
                    output: output.clone(),
                    provenance: provenance.remove(engine_id),
                };
                (engine_id.clone(), result)
            })
            .collect();
        Self {
            workflow,
            engine_results,
        }
    }
}

#[derive(Serialize, ToSchema)]
struct FaceUploadResponse {
    engine_id: String,
    witness_prompt: String,
    analysis: serde_json::Value,
    is_mock_data: bool,
    /// `image-cv-capture` when MediaPipe landmarks drove the analysis,
    /// `image-heuristic-capture` when the engine fell back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    computation_mode: Option<String>,
    /// Engine backend identifier (`mediapipe-face-cv`, `heuristic-image-landmark-hook`, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    backend: Option<String>,
    /// W3E:face-reading:07 provenance block emitted by the engine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    provenance: Option<serde_json::Value>,
    /// Landmark summary (source, version, count, timing); never the raw landmark array.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    landmark_analysis: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct BirthBlueprintSynthesisSchema {
    themes: Vec<String>,
    alignments: Vec<String>,
    tensions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct DailyPracticeSynthesisSchema {
    practices: Vec<String>,
    timing_notes: Vec<String>,
    cautions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct DecisionSupportSynthesisSchema {
    options_summary: Vec<String>,
    decision_lenses: Vec<String>,
    risks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct SelfInquirySynthesisSchema {
    inquiry_threads: Vec<String>,
    shadow_themes: Vec<String>,
    reflection_prompts: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct CreativeExpressionSynthesisSchema {
    creative_seeds: Vec<String>,
    modality_alignment: Vec<String>,
    blockers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct FullSpectrumSynthesisSchema {
    integrative_themes: Vec<String>,
    cross_system_alignments: Vec<String>,
    developmental_edges: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct BirthBlueprintWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<BirthBlueprintSynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct DailyPracticeWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<DailyPracticeSynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct DecisionSupportWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<DecisionSupportSynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct SelfInquiryWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<SelfInquirySynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct CreativeExpressionWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<CreativeExpressionSynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct FullSpectrumWorkflowResultSchema {
    workflow_id: String,
    engine_outputs: std::collections::HashMap<String, EngineOutput>,
    synthesis: Option<FullSpectrumSynthesisSchema>,
    total_time_ms: f64,
    timestamp: chrono::DateTime<chrono::Utc>,
}

struct ResolvedBirthDetails {
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    latitude: f64,
    longitude: f64,
    timezone_offset_hours: f64,
}

fn chart_validation_error(
    message: impl Into<String>,
    details: Option<serde_json::Value>,
) -> (StatusCode, Json<ErrorResponse>) {
    ErrorMapper::response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "VALIDATION_ERROR",
        message,
        details,
    )
}

fn parse_explicit_timezone_offset(tz: &str) -> Option<f64> {
    if !(tz.starts_with('+') || tz.starts_with('-')) {
        return None;
    }

    let parts: Vec<&str> = tz[1..].split(':').collect();
    let sign = if tz.starts_with('-') { -1.0 } else { 1.0 };
    let hours = parts.first()?.parse::<f64>().ok()?;
    let minutes = parts
        .get(1)
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(0.0);

    Some(sign * (hours + (minutes / 60.0)))
}

#[allow(clippy::result_large_err)]
fn resolve_timezone_offset(
    timezone: &str,
    local_datetime: NaiveDateTime,
) -> Result<f64, (StatusCode, Json<ErrorResponse>)> {
    let trimmed = timezone.trim();
    if trimmed.is_empty() {
        return Err(chart_validation_error(
            "birth_data.timezone is required for chart calculations.",
            Some(serde_json::json!({ "field": "birth_data.timezone" })),
        ));
    }

    if trimmed.eq_ignore_ascii_case("utc") || trimmed.eq_ignore_ascii_case("gmt") {
        return Ok(0.0);
    }

    if let Some(offset) = parse_explicit_timezone_offset(trimmed) {
        return Ok(offset);
    }

    let timezone: Tz = trimmed.parse().map_err(|_| {
        chart_validation_error(
            format!("Unsupported IANA timezone '{}'.", trimmed),
            Some(serde_json::json!({ "field": "birth_data.timezone" })),
        )
    })?;

    match timezone.from_local_datetime(&local_datetime) {
        LocalResult::Single(value) | LocalResult::Ambiguous(value, _) => {
            Ok(value.offset().fix().local_minus_utc() as f64 / 3600.0)
        }
        LocalResult::None => Err(chart_validation_error(
            format!(
                "Timezone '{}' does not map to a valid local time for the provided birth datetime.",
                trimmed
            ),
            Some(serde_json::json!({ "field": "birth_data.timezone" })),
        )),
    }
}

// ─── Engine permission scopes (W3E slot 20 / #913) ───────────────────────────
//
// Production keys carry explicit per-engine permissions ("panchanga:read", ...)
// but nothing enforced them on the engine routes: a key scoped to one engine
// could execute every engine. JWT and Cloudflare Access principals carry only
// "basic:access" by design and are governed by tier, so the scope rule applies
// to API-key principals (no `jti`) only.
//
// ENGINE_SCOPE_MODE selects behaviour:
//   off     — no check
//   audit   — log + metric when a key lacks the scope, request proceeds (default)
//   enforce — 403 ENGINE_SCOPE_FORBIDDEN

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EngineScopeMode {
    Off,
    Audit,
    Enforce,
}

impl EngineScopeMode {
    pub(crate) fn from_env() -> Self {
        Self::parse(std::env::var("ENGINE_SCOPE_MODE").ok().as_deref())
    }

    pub(crate) fn parse(raw: Option<&str>) -> Self {
        match raw.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("off") | Some("disabled") | Some("0") | Some("false") => Self::Off,
            Some("enforce") | Some("strict") | Some("deny") => Self::Enforce,
            _ => Self::Audit,
        }
    }
}

/// The permission an API key needs to execute `engine_id`.
pub(crate) fn engine_scope_permission(engine_id: &str) -> String {
    format!("{engine_id}:read")
}

/// Whether `user` may execute `engine_id` under the scope rule.
///
/// Returns `Ok(())` when allowed and `Err(required_permission)` when an API-key
/// principal lacks the scope. `is_api_key` comes from the middleware's
/// [`ApiKeyPrincipal`] marker, never from `AuthUser` fields: JWT and Cloudflare
/// Access principals (which may also have no `jti`) are tier-governed and always
/// allowed here.
pub(crate) fn check_engine_scope(
    user: &AuthUser,
    engine_id: &str,
    is_api_key: bool,
) -> Result<(), String> {
    if !is_api_key {
        return Ok(());
    }
    let required = engine_scope_permission(engine_id);
    let allowed = user
        .permissions
        .iter()
        .any(|perm| perm == &required || perm == "engines:*" || perm == "admin:*" || perm == "*");
    if allowed {
        Ok(())
    } else {
        Err(required)
    }
}

/// Apply the scope rule for one engine under the configured mode.
pub(crate) fn enforce_engine_scope(
    user: &AuthUser,
    is_api_key: bool,
    engine_id: &str,
    route: &'static str,
) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    enforce_engine_scope_with_mode(
        user,
        is_api_key,
        engine_id,
        route,
        EngineScopeMode::from_env(),
    )
}

/// Scope rule for composed routes (assets, witness) that run a fixed set of
/// engines and already tolerate an engine being unavailable: an engine the
/// principal is not entitled to is simply not executed, and is absent from the
/// route's `engines_used` / `engines_available` list. Logs and metrics match
/// [`enforce_engine_scope`]; `audit` and `off` never exclude anything.
pub(crate) fn engine_scope_allows(
    user: &AuthUser,
    is_api_key: bool,
    engine_id: &str,
    route: &'static str,
) -> bool {
    enforce_engine_scope(user, is_api_key, engine_id, route).is_ok()
}

fn enforce_engine_scope_with_mode(
    user: &AuthUser,
    is_api_key: bool,
    engine_id: &str,
    route: &'static str,
    mode: EngineScopeMode,
) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    if mode == EngineScopeMode::Off {
        return Ok(());
    }
    match check_engine_scope(user, engine_id, is_api_key) {
        Ok(()) => Ok(()),
        Err(required) => {
            tracing::warn!(
                user_id = %user.user_id,
                tier = %user.tier,
                engine_id,
                route,
                required_permission = %required,
                mode = ?mode,
                "engine scope missing on API key"
            );
            match mode {
                EngineScopeMode::Enforce => {
                    noesis_metrics::record_api_error("ENGINE_SCOPE_FORBIDDEN");
                    Err(ErrorMapper::response(
                        StatusCode::FORBIDDEN,
                        "ENGINE_SCOPE_FORBIDDEN",
                        format!("This API key is not permitted to execute engine '{engine_id}'."),
                        Some(serde_json::json!({
                            "engine_id": engine_id,
                            "required_permission": required,
                        })),
                    ))
                }
                _ => {
                    noesis_metrics::record_api_error("ENGINE_SCOPE_AUDIT");
                    Ok(())
                }
            }
        }
    }
}

fn inject_internal_auth_context(mut input: EngineInput, user: &AuthUser) -> EngineInput {
    input.options.insert(
        "_auth".to_string(),
        serde_json::json!({ "user_id": user.user_id.clone() }),
    );
    input
}

/// Validate common `EngineInput` fields at the API boundary.
///
/// Checks:
/// - `birth_data` coordinate bounds when present (lat [-90,90], lon [-180,180])
/// - `birth_data.date` format (YYYY-MM-DD)
/// - `options` map does not exceed a safe size cap (prevents memory exhaustion)
///
/// Returns an HTTP 422 error response on validation failure.
#[allow(clippy::result_large_err)]
fn validate_engine_input(input: &EngineInput) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    if let Some(ref bd) = input.birth_data {
        if let Err(msg) = bd.validate() {
            return Err(ErrorMapper::response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
                msg,
                None,
            ));
        }
    }

    // Cap the options map to 64 entries to prevent unbounded memory usage.
    if input.options.len() > 64 {
        return Err(ErrorMapper::response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VALIDATION_ERROR",
            format!(
                "options map exceeds the maximum allowed size of 64 entries (got {})",
                input.options.len()
            ),
            None,
        ));
    }

    Ok(())
}

fn effective_media_consent<'a>(input: &'a EngineInput, media_key: &str) -> Option<&'a Value> {
    input.options.get("consent").or_else(|| {
        input
            .options
            .get(media_key)
            .and_then(|media| media.get("consent"))
    })
}

#[allow(clippy::result_large_err)]
pub(crate) fn require_consent_scope(
    engine_id: &str,
    required_scope: &str,
    consent: Option<&Value>,
) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    let valid = consent
        .filter(|value| value.get("granted").and_then(Value::as_bool) == Some(true))
        .and_then(|value| value.get("scopes"))
        .and_then(Value::as_array)
        .is_some_and(|scopes| {
            scopes
                .iter()
                .any(|scope| scope.as_str() == Some(required_scope))
        });

    if valid {
        return Ok(());
    }

    Err(ErrorMapper::response(
        StatusCode::UNPROCESSABLE_ENTITY,
        "CONSENT_REQUIRED",
        format!(
            "{} requires granted consent with scope '{}'.",
            engine_id, required_scope
        ),
        Some(serde_json::json!({
            "engine_id": engine_id,
            "required_scope": required_scope,
        })),
    ))
}

/// Enforce the same per-engine consent rules as the merged TypeScript SDK.
#[allow(clippy::result_large_err)]
fn validate_focus_engine_consent(
    engine_id: &str,
    input: &EngineInput,
) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    match engine_id {
        "biofield" | "biofield-capture" if input.options.contains_key("image_data") => {
            require_consent_scope(
                engine_id,
                "biofield-capture",
                effective_media_consent(input, "image_data"),
            )
        }
        "face-reading" if input.options.contains_key("image_data") => require_consent_scope(
            engine_id,
            "face-image",
            effective_media_consent(input, "image_data"),
        ),
        "raaga" if input.options.contains_key("audio_ref") => require_consent_scope(
            engine_id,
            "raaga-audio",
            effective_media_consent(input, "audio_ref"),
        ),
        "sigil-forge"
            if input.options.get("generate_image").and_then(Value::as_bool) == Some(true) =>
        {
            require_consent_scope(engine_id, "sigil-gen", input.options.get("consent"))
        }
        _ => Ok(()),
    }
}

fn should_persist_engine_output(engine_id: &str) -> bool {
    engine_id != "biofield-capture"
}

#[allow(clippy::result_large_err)]
fn resolve_birth_details(
    input: &EngineInput,
) -> Result<ResolvedBirthDetails, (StatusCode, Json<ErrorResponse>)> {
    let birth_data = input.birth_data.as_ref().ok_or_else(|| {
        chart_validation_error(
            "birth_data is required to generate a Vedic chart bundle.",
            Some(serde_json::json!({ "field": "birth_data" })),
        )
    })?;

    let time_string = birth_data.time.as_deref().ok_or_else(|| {
        chart_validation_error(
            "birth_data.time is required to generate precise D1 and D9 chart geometry.",
            Some(serde_json::json!({ "field": "birth_data.time" })),
        )
    })?;

    let date = NaiveDate::parse_from_str(&birth_data.date, "%Y-%m-%d").map_err(|error| {
        chart_validation_error(
            format!("birth_data.date must use YYYY-MM-DD: {}", error),
            Some(serde_json::json!({ "field": "birth_data.date" })),
        )
    })?;

    let time = NaiveTime::parse_from_str(time_string, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(time_string, "%H:%M:%S"))
        .map_err(|error| {
            chart_validation_error(
                format!("birth_data.time must use HH:MM or HH:MM:SS: {}", error),
                Some(serde_json::json!({ "field": "birth_data.time" })),
            )
        })?;

    let local_datetime = NaiveDateTime::new(date, time);
    let timezone_offset_hours = resolve_timezone_offset(&birth_data.timezone, local_datetime)?;

    Ok(ResolvedBirthDetails {
        year: date.year(),
        month: date.month(),
        day: date.day(),
        hour: time.hour(),
        minute: time.minute(),
        second: time.second(),
        latitude: birth_data.latitude,
        longitude: birth_data.longitude,
        timezone_offset_hours,
    })
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// GET /health -- Enhanced liveness probe with uptime and resource counts
#[utoipa::path(
    get,
    path = "/health",
    tag = "health",
    responses(
        (status = 200, description = "Service is healthy", body = HealthResponse),
    )
)]
async fn health_handler(State(state): State<AppState>) -> Json<HealthResponse> {
    let uptime = state.startup_time.elapsed().as_secs();
    let engines_loaded = state.orchestrator.list_engines().len();
    let workflows_loaded = state.orchestrator.list_workflows().len();

    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: uptime,
        engines_loaded,
        workflows_loaded,
    })
}

/// GET /ready -- Readiness probe checking dependencies
#[utoipa::path(
    get,
    path = "/ready",
    tag = "health",
    responses(
        (status = 200, description = "Service is ready", body = ReadinessResponse),
        (status = 503, description = "Service is not ready", body = ReadinessResponse),
    )
)]
async fn readiness_handler(State(state): State<AppState>) -> impl IntoResponse {
    // Check Redis/cache health
    let redis_status = match state.cache.health_check().await {
        Ok(true) => "ok",
        _ => "down",
    };

    let postgres_status = match state.auth.pool() {
        Some(pool) => match tokio::time::timeout(
            Duration::from_secs(2),
            sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool),
        )
        .await
        {
            Ok(Ok(_)) => "ok",
            _ => "down",
        },
        None => "disabled",
    };

    // Check orchestrator readiness
    let orchestrator_status = match state.orchestrator.is_ready().await {
        Ok(true) => "ready",
        _ => "not_ready",
    };

    let (bridge_status, bridge_engines, bridge_failed_engines) =
        match state.bridge().readiness_status().await {
            Ok(status) => (
                if status.failed_engines.is_empty() {
                    "available".to_string()
                } else {
                    "degraded".to_string()
                },
                status
                    .engines
                    .into_iter()
                    .map(|engine| BridgeEngineStatus {
                        engine_id: engine.engine_id,
                        healthy: engine.healthy,
                        detail: engine.detail,
                        latency_ms: engine.latency_ms,
                    })
                    .collect(),
                status.failed_engines,
            ),
            Err(err) => (
                "unreachable".to_string(),
                vec![BridgeEngineStatus {
                    engine_id: "ts-sidecar".to_string(),
                    healthy: false,
                    detail: err.to_string(),
                    latency_ms: 0,
                }],
                vec!["ts-sidecar".to_string()],
            ),
        };

    let overall_ready = redis_status == "ok"
        && postgres_status == "ok"
        && orchestrator_status == "ready"
        && bridge_status == "available";
    let overall_status = if overall_ready { "ready" } else { "not_ready" };

    let response = ReadinessResponse {
        redis: redis_status.to_string(),
        postgres: postgres_status.to_string(),
        orchestrator: orchestrator_status.to_string(),
        bridge_status,
        bridge_engines,
        bridge_failed_engines,
        overall_status: overall_status.to_string(),
    };

    if overall_ready {
        (StatusCode::OK, Json(response)).into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, Json(response)).into_response()
    }
}

async fn probe_dependency_sidecar(
    id: &'static str,
    base_url: String,
    timeout: Duration,
    disabled: bool,
) -> DependencyHealthEntry {
    if disabled {
        return DependencyHealthEntry {
            id: id.to_string(),
            status: "unavailable".to_string(),
            reason: "disabled by configuration".to_string(),
        };
    }

    let client = match reqwest::Client::builder()
        .connect_timeout(timeout)
        .timeout(timeout)
        .build()
    {
        Ok(client) => client,
        Err(_) => {
            return DependencyHealthEntry {
                id: id.to_string(),
                status: "unavailable".to_string(),
                reason: "health client unavailable".to_string(),
            };
        }
    };

    let health_url = format!("{}/health", base_url.trim_end_matches('/'));
    match client.get(health_url).send().await {
        Ok(response) if response.status().is_success() => {
            // A 200 alone is not readiness: sidecars report their own
            // `capability_status` (available | degraded | unavailable). A face
            // service whose MediaPipe graph failed to initialise still answers
            // 200, and must not be advertised as ready.
            let body = response.json::<Value>().await.ok();
            let capability = body
                .as_ref()
                .and_then(|b| b.get("capability_status"))
                .and_then(Value::as_str)
                .map(str::to_string);
            match capability.as_deref() {
                None | Some("available") => DependencyHealthEntry {
                    id: id.to_string(),
                    status: "ready".to_string(),
                    reason: "health check passed".to_string(),
                },
                Some("degraded") => DependencyHealthEntry {
                    id: id.to_string(),
                    status: "degraded".to_string(),
                    reason: "sidecar reports degraded capability".to_string(),
                },
                Some(_) => DependencyHealthEntry {
                    id: id.to_string(),
                    status: "unavailable".to_string(),
                    reason: "sidecar reports capability unavailable".to_string(),
                },
            }
        }
        Ok(_) => DependencyHealthEntry {
            id: id.to_string(),
            status: "unavailable".to_string(),
            reason: "health check failed".to_string(),
        },
        Err(error) if error.is_timeout() => DependencyHealthEntry {
            id: id.to_string(),
            status: "unavailable".to_string(),
            reason: "health check timed out".to_string(),
        },
        Err(_) => DependencyHealthEntry {
            id: id.to_string(),
            status: "unavailable".to_string(),
            reason: "health check failed".to_string(),
        },
    }
}

/// GET /health/dependencies -- bounded, non-generative dependency probes.
#[utoipa::path(
    get,
    path = "/health/dependencies",
    tag = "health",
    responses(
        (status = 200, description = "Dependency status report", body = DependencyHealthResponse),
    )
)]
async fn dependency_health_handler(
    State(state): State<AppState>,
    Extension(config): Extension<Arc<DependencyHealthConfig>>,
) -> Json<DependencyHealthResponse> {
    let registered = state.orchestrator.list_engines();
    let bridge_probe = tokio::time::timeout(
        Duration::from_millis(500),
        state.bridge().readiness_status(),
    );
    let biofield_probe = probe_dependency_sidecar(
        "biofield-cv",
        config.biofield_url.clone(),
        config.biofield_timeout,
        false,
    );
    let face_probe = probe_dependency_sidecar(
        "mediapipe-face-mesh",
        config.face_url.clone(),
        config.face_timeout,
        config.face_disabled,
    );

    let (bridge_result, biofield_sidecar, face_sidecar) =
        tokio::join!(bridge_probe, biofield_probe, face_probe);

    let mut engines = Vec::with_capacity(4);
    for id in ["biofield", "face-reading"] {
        let ready = registered.iter().any(|registered_id| registered_id == id);
        engines.push(DependencyHealthEntry {
            id: id.to_string(),
            status: if ready { "ready" } else { "unavailable" }.to_string(),
            reason: if ready {
                "registered in native runtime"
            } else {
                "not registered in native runtime"
            }
            .to_string(),
        });
    }

    for id in noesis_bridge::P4_TS_FOCUS_ENGINE_IDS {
        let bridge_engine = bridge_result
            .as_ref()
            .ok()
            .and_then(|result| result.as_ref().ok())
            .and_then(|status| status.engines.iter().find(|engine| engine.engine_id == id));
        let ready = bridge_engine.is_some_and(|engine| engine.healthy);
        engines.push(DependencyHealthEntry {
            id: id.to_string(),
            status: if ready { "ready" } else { "unavailable" }.to_string(),
            reason: if ready {
                "registered in TypeScript runtime"
            } else {
                "TypeScript runtime unavailable"
            }
            .to_string(),
        });
    }

    let sidecars = vec![biofield_sidecar, face_sidecar];
    let providers = config
        .configured_providers
        .iter()
        .map(|id| DependencyHealthEntry {
            id: id.clone(),
            status: "ready".to_string(),
            reason: "configured".to_string(),
        })
        .collect::<Vec<_>>();
    let all_entries = engines
        .iter()
        .chain(sidecars.iter())
        .chain(providers.iter());
    let status = if all_entries
        .clone()
        .any(|entry| entry.status == "unavailable")
    {
        "unavailable"
    } else if all_entries.clone().any(|entry| entry.status == "degraded") {
        "degraded"
    } else {
        "ready"
    };

    Json(DependencyHealthResponse {
        status: status.to_string(),
        engines,
        sidecars,
        providers,
    })
}

/// GET /metrics -- Prometheus metrics endpoint
async fn metrics_handler(State(state): State<AppState>) -> impl IntoResponse {
    // Sync per-layer cache stats before encoding so Prometheus sees fresh values
    let cache_stats = state.cache.get_stats().await;
    state.metrics.update_cache_layer_stats(
        cache_stats.l1_hits,
        cache_stats.l2_hits,
        cache_stats.l3_hits,
        cache_stats.cache_misses,
        cache_stats.total_requests,
    );

    match state.metrics.get_metrics_text() {
        Ok(text) => (StatusCode::OK, text).into_response(),
        Err(e) => {
            tracing::error!("Failed to encode metrics: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal metrics error".to_string(),
            )
                .into_response()
        }
    }
}

/// GET /api/v1/status -- list registered engines and workflows
#[utoipa::path(
    get,
    path = "/api/v1/status",
    tag = "health",
    responses(
        (status = 200, description = "List of engines and workflows", body = StatusResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn status_handler(State(state): State<AppState>) -> Json<StatusResponse> {
    let engines = state.orchestrator.list_engines();
    let workflows = state
        .orchestrator
        .list_workflows()
        .iter()
        .map(|w| WorkflowSummary {
            id: w.id.clone(),
            name: w.name.clone(),
            description: w.description.clone(),
            engine_count: w.engine_ids.len(),
        })
        .collect();

    Json(StatusResponse { engines, workflows })
}

// ---------------------------------------------------------------------------
// Native Vedic chart computation (Swiss Ephemeris, Lahiri ayanamsa, whole-sign)
// ---------------------------------------------------------------------------

const NAKSHATRA_NAMES: [&str; 27] = [
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashlesha",
    "Magha",
    "Purva Phalguni",
    "Uttara Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyeshtha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Shravana",
    "Dhanishtha",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
];

const VEDIC_SIGN_NAMES: [&str; 12] = [
    "aries",
    "taurus",
    "gemini",
    "cancer",
    "leo",
    "virgo",
    "libra",
    "scorpio",
    "sagittarius",
    "capricorn",
    "aquarius",
    "pisces",
];

const VEDIC_SIGN_LORDS: [&str; 12] = [
    "Mars", "Venus", "Mercury", "Moon", "Sun", "Mercury", "Venus", "Mars", "Jupiter", "Saturn",
    "Saturn", "Jupiter",
];

/// 9 classical Vedic planets mapped to their familiar names.
const VEDIC_PLANETS: &[(HDPlanet, &str)] = &[
    (HDPlanet::Sun, "Sun"),
    (HDPlanet::Moon, "Moon"),
    (HDPlanet::Mars, "Mars"),
    (HDPlanet::Mercury, "Mercury"),
    (HDPlanet::Jupiter, "Jupiter"),
    (HDPlanet::Venus, "Venus"),
    (HDPlanet::Saturn, "Saturn"),
    (HDPlanet::NorthNode, "Rahu"),
    (HDPlanet::SouthNode, "Ketu"),
];

/// Lahiri (Chitrapaksha) ayanamsa in degrees for a given Julian Day.
fn lahiri_ayanamsa(jd: f64) -> f64 {
    let t = (jd - 2451545.0) / 36525.0;
    23.85 + t * 1.3968 // ~50.3"/year drift
}

/// Julian Day (UT) from a UTC chrono DateTime.
fn jd_from_utc(dt: &chrono::DateTime<chrono::Utc>) -> f64 {
    // J2000.0 = 2000-01-01 12:00:00 UTC = unix timestamp 946728000
    2451545.0 + (dt.timestamp() - 946728000) as f64 / 86_400.0
}

/// Tropical ascendant in degrees [0,360) for a given Julian Day and location.
fn tropical_ascendant(jd: f64, lat: f64, lng: f64) -> f64 {
    let t = (jd - 2451545.0) / 36525.0;
    // GMST in degrees
    let gmst = (280.460_618_37 + 360.985_647_366_29 * (jd - 2451545.0) + 0.000_387_933 * t * t
        - t * t * t / 38_710_000.0)
        .rem_euclid(360.0);
    let lst = (gmst + lng).rem_euclid(360.0);
    let ramc = lst.to_radians();
    let eps = (23.439_291_111 - 0.013_004_167 * t).to_radians();
    let lat_r = lat.to_radians();
    // Standard Ascendant: tan(ASC) = cos(RAMC) / -(sin(RAMC)*cos(ε) + tan(φ)*sin(ε))
    let num = ramc.cos();
    let den = -(ramc.sin() * eps.cos() + lat_r.tan() * eps.sin());
    f64::atan2(num, den).to_degrees().rem_euclid(360.0)
}

/// (nakshatra name, pada 1-4) from a sidereal longitude [0,360).
fn nakshatra_and_pada(sidereal: f64) -> (&'static str, u8) {
    let idx = ((sidereal * 27.0 / 360.0) as usize).min(26);
    let frac = sidereal * 27.0 / 360.0 - idx as f64;
    let pada = ((frac * 4.0) as u8 + 1).min(4);
    (NAKSHATRA_NAMES[idx], pada)
}

/// Navamsa (D9) sign index [0,11] from D1 sign index and degree within that sign.
fn navamsa_sign_idx(d1_sign: usize, degree_in_sign: f64) -> usize {
    let nav_num = (degree_in_sign / (30.0 / 9.0)) as usize; // 0..8
    (9 * d1_sign + nav_num) % 12
}

/// Build a JSON D1 (Rashi) chart from Swiss Ephemeris tropical planet positions.
fn build_d1_chart(
    birth: &ResolvedBirthDetails,
    jd: f64,
    ayanamsa: f64,
    planet_positions: &[(HDPlanet, noesis_orchestrator::PlanetPosition)],
) -> serde_json::Value {
    let trop_asc = tropical_ascendant(jd, birth.latitude, birth.longitude);
    let sid_asc = (trop_asc - ayanamsa).rem_euclid(360.0);
    let asc_sign_idx = (sid_asc / 30.0) as usize % 12;
    let asc_degree = sid_asc % 30.0;
    let (asc_nak, asc_pada) = nakshatra_and_pada(sid_asc);

    let mut planets_json: Vec<serde_json::Value> = Vec::new();
    let mut moon_json = serde_json::json!({ "sign": "aries", "degree": 0.0, "nakshatra": "Ashwini", "pada": 1, "rashi_lord": "Mars" });
    let mut sun_sid = 0.0_f64;
    let mut moon_sid = 0.0_f64;

    for (hd_planet, vedic_name) in VEDIC_PLANETS {
        let Some((_, pp)) = planet_positions
            .iter()
            .find(|(p, _)| *p as i32 == *hd_planet as i32)
        else {
            continue;
        };
        let sid_lon = (pp.longitude - ayanamsa).rem_euclid(360.0);
        let sign_idx = (sid_lon / 30.0) as usize % 12;
        let degree = sid_lon % 30.0;
        let (nak, pada) = nakshatra_and_pada(sid_lon);
        let house = ((sign_idx + 12 - asc_sign_idx) % 12 + 1) as u8;

        planets_json.push(serde_json::json!({
            "name": vedic_name,
            "longitude": sid_lon,
            "sign": VEDIC_SIGN_NAMES[sign_idx],
            "degree": degree,
            "minutes": (degree.fract() * 60.0).floor(),
            "house": house,
            "is_retrograde": pp.speed < 0.0,
            "is_combust": false,
            "nakshatra": nak,
            "pada": pada,
            "speed": pp.speed,
            "latitude": pp.latitude,
        }));

        if *vedic_name == "Moon" {
            moon_sid = sid_lon;
            moon_json = serde_json::json!({
                "sign": VEDIC_SIGN_NAMES[sign_idx],
                "degree": degree,
                "nakshatra": nak,
                "pada": pada,
                "rashi_lord": VEDIC_SIGN_LORDS[sign_idx],
            });
        }
        if *vedic_name == "Sun" {
            sun_sid = sid_lon;
        }
    }

    let houses: Vec<serde_json::Value> = (0u8..12).map(|i| {
        let sign = (asc_sign_idx + i as usize) % 12;
        let hn = i + 1;
        serde_json::json!({
            "number": hn,
            "sign": VEDIC_SIGN_NAMES[sign],
            "cusp": sign as f64 * 30.0,
            "degree": 0.0,
            "house_type": match hn { 1|5|9 => "dharma", 2|6|10 => "artha", 3|7|11 => "kama", _ => "moksha" },
            "is_kendra": matches!(hn, 1|4|7|10),
            "is_panapara": matches!(hn, 2|5|8|11),
            "is_apoklima": matches!(hn, 3|6|9|12),
        })
    }).collect();

    let pof = (sid_asc + moon_sid - sun_sid).rem_euclid(360.0);

    serde_json::json!({
        "native": {
            "birth_date": format!("{:04}-{:02}-{:02}", birth.year, birth.month, birth.day),
            "birth_time": format!("{:02}:{:02}:{:02}", birth.hour, birth.minute, birth.second),
            "latitude": birth.latitude,
            "longitude": birth.longitude,
            "timezone": birth.timezone_offset_hours,
        },
        "ayanamsa": ayanamsa,
        "house_system": "whole_sign",
        "planets": planets_json,
        "houses": houses,
        "ascendant": { "sign": VEDIC_SIGN_NAMES[asc_sign_idx], "degree": asc_degree, "nakshatra": asc_nak, "pada": asc_pada },
        "moon": moon_json,
        "special_points": { "lagna": sid_asc, "midheaven": serde_json::Value::Null, "part_of_fortune": pof },
        "notes": ["Native computation via Swiss Ephemeris (Lahiri ayanamsa, whole-sign houses)"],
    })
}

/// Build a JSON D9 (Navamsa) chart from the D1 chart JSON.
fn build_d9_chart(_birth: &ResolvedBirthDetails, d1: &serde_json::Value) -> serde_json::Value {
    let asc_sign_name = d1["ascendant"]["sign"].as_str().unwrap_or("aries");
    let asc_sign_idx = VEDIC_SIGN_NAMES
        .iter()
        .position(|&s| s == asc_sign_name)
        .unwrap_or(0);
    let asc_degree = d1["ascendant"]["degree"].as_f64().unwrap_or(0.0);
    let d9_lagna_idx = navamsa_sign_idx(asc_sign_idx, asc_degree);

    let empty = vec![];
    let planets = d1["planets"].as_array().unwrap_or(&empty);

    let mut vargottama: Vec<&str> = Vec::new();
    let mut navamsa_positions: Vec<serde_json::Value> = Vec::new();

    for planet in planets {
        let name = planet["name"].as_str().unwrap_or("");
        let d1_sign = VEDIC_SIGN_NAMES
            .iter()
            .position(|&s| s == planet["sign"].as_str().unwrap_or(""))
            .unwrap_or(0);
        let degree = planet["degree"].as_f64().unwrap_or(0.0);
        let d9_sign = navamsa_sign_idx(d1_sign, degree);
        let nav_deg = (degree % (30.0 / 9.0)) * 9.0;
        let is_varg = d1_sign == d9_sign;
        if is_varg {
            vargottama.push(name);
        }
        navamsa_positions.push(serde_json::json!({
            "planet": name,
            "sign": VEDIC_SIGN_NAMES[d9_sign],
            "degree": nav_deg,
            "is_vargottama": is_varg,
        }));
    }

    serde_json::json!({
        "source": d1["native"].clone(),
        "navamsa_positions": navamsa_positions,
        "vargottama": vargottama,
        "d9_lagna": VEDIC_SIGN_NAMES[d9_lagna_idx],
    })
}

/// POST /api/v1/charts/vedic -- return the D1/D9 chart bundle used by AstroLens
#[utoipa::path(
    post,
    path = "/api/v1/charts/vedic",
    tag = "charts",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Vedic D1 and D9 chart bundle", body = VedicChartBundleResponseSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
        (status = 500, description = "Native ephemeris calculation failed", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn vedic_chart_handler(
    State(state): State<AppState>,
    Json(input): Json<EngineInput>,
) -> Result<Json<VedicChartBundleResponse>, (StatusCode, Json<ErrorResponse>)> {
    let metric_label = "chart:vedic";
    let start = Instant::now();

    let birth = match resolve_birth_details(&input) {
        Ok(v) => v,
        Err(e) => {
            state.metrics.record_engine_calculation_with_status(
                metric_label,
                "failure",
                start.elapsed().as_secs_f64(),
            );
            state
                .metrics
                .record_engine_calculation_error(metric_label, "validation_error");
            return Err(e);
        }
    };

    // Convert local birth time to UTC for Swiss Ephemeris
    let offset_secs = (birth.timezone_offset_hours * 3600.0) as i64;
    let naive_dt = chrono::NaiveDateTime::new(
        chrono::NaiveDate::from_ymd_opt(birth.year, birth.month, birth.day)
            .expect("validated date"),
        chrono::NaiveTime::from_hms_opt(birth.hour, birth.minute, birth.second)
            .expect("validated time"),
    );
    let utc_dt = (naive_dt - chrono::Duration::seconds(offset_secs)).and_utc();

    // Ephemeris calls are synchronous (C library with global mutex); run off the async thread.
    let birth_for_task = ResolvedBirthDetails {
        year: birth.year,
        month: birth.month,
        day: birth.day,
        hour: birth.hour,
        minute: birth.minute,
        second: birth.second,
        latitude: birth.latitude,
        longitude: birth.longitude,
        timezone_offset_hours: birth.timezone_offset_hours,
    };

    let chart_result = tokio::task::spawn_blocking(move || {
        let ephe = EphemerisCalculator::new("");
        let jd = jd_from_utc(&utc_dt);
        let ayanamsa = lahiri_ayanamsa(jd);

        let mut positions: Vec<(HDPlanet, noesis_orchestrator::PlanetPosition)> = Vec::new();
        for (planet, _) in VEDIC_PLANETS {
            match ephe.get_planet_position(*planet, &utc_dt) {
                Ok(pos) => positions.push((*planet, pos)),
                Err(e) => return Err(format!("Planet {:?}: {}", planet, e)),
            }
        }

        let d1 = build_d1_chart(&birth_for_task, jd, ayanamsa, &positions);
        let d9 = build_d9_chart(&birth_for_task, &d1);
        Ok((d1, d9))
    })
    .await
    .map_err(|_| {
        state.metrics.record_engine_calculation_with_status(
            metric_label,
            "failure",
            start.elapsed().as_secs_f64(),
        );
        state
            .metrics
            .record_engine_calculation_error(metric_label, "task_panic");
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "CALCULATION_ERROR",
            "Vedic chart task panicked",
            None,
        )
    })?
    .map_err(|e| {
        state.metrics.record_engine_calculation_with_status(
            metric_label,
            "failure",
            start.elapsed().as_secs_f64(),
        );
        state
            .metrics
            .record_engine_calculation_error(metric_label, "ephemeris_error");
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "CALCULATION_ERROR",
            e,
            None,
        )
    })?;

    state.metrics.record_engine_calculation_with_status(
        metric_label,
        "success",
        start.elapsed().as_secs_f64(),
    );
    Ok(Json(VedicChartBundleResponse {
        d1: chart_result.0,
        d9: chart_result.1,
    }))
}

/// POST /api/v1/charts/vedic-lineage -- compute deterministic `noesis.vedic-lineage.v1`
/// calculators for one subject or a two-subject synastry pair using derived sidereal longitudes.
#[utoipa::path(
    post,
    path = "/api/v1/charts/vedic-lineage",
    tag = "charts",
    request_body = VedicLineageRequestSchema,
    responses(
        (status = 200, description = "Deterministic noesis.vedic-lineage.v1 profile or dyad bundle", body = VedicLineageResponseSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn vedic_lineage_handler(
    State(state): State<AppState>,
    Json(req): Json<VedicLineageRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    use noesis_vedic_api::lineage::{
        canonical_lineage_citations, derive_lineage_bundle, derive_lineage_profile,
        dig_vs_kala_overlay, KarakaScheme, LineagePolicy, LongevitySelectorSpec,
        LINEAGE_SCHEMA_VERSION,
    };

    let metric_label = "chart:vedic-lineage";
    let start = Instant::now();

    let payload = match req.subjects.as_slice() {
        [single] => match derive_lineage_profile(single) {
            Ok(profile) => serde_json::json!({
                "schema": LINEAGE_SCHEMA_VERSION,
                "source": "local-computation",
                "default_karaka_scheme": KarakaScheme::SevenGraha,
                "dig_vs_kala_chakra": dig_vs_kala_overlay(),
                "profiles": [profile],
                "longevity_selector": LongevitySelectorSpec::default(),
                "policy": LineagePolicy::default(),
                "citations": canonical_lineage_citations(),
            }),
            Err(err) => {
                state.metrics.record_engine_calculation_with_status(
                    metric_label,
                    "failure",
                    start.elapsed().as_secs_f64(),
                );
                state
                    .metrics
                    .record_engine_calculation_error(metric_label, "validation_error");
                return Err(ErrorMapper::response(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "VALIDATION_ERROR",
                    err.to_string(),
                    None,
                ));
            }
        },
        [subject_a, subject_b] => match derive_lineage_bundle(subject_a, subject_b) {
            Ok(bundle) => serde_json::to_value(bundle).map_err(|err| {
                ErrorMapper::response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "SERIALIZATION_ERROR",
                    err.to_string(),
                    None,
                )
            })?,
            Err(err) => {
                state.metrics.record_engine_calculation_with_status(
                    metric_label,
                    "failure",
                    start.elapsed().as_secs_f64(),
                );
                state
                    .metrics
                    .record_engine_calculation_error(metric_label, "validation_error");
                return Err(ErrorMapper::response(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "VALIDATION_ERROR",
                    err.to_string(),
                    None,
                ));
            }
        },
        _ => {
            state.metrics.record_engine_calculation_with_status(
                metric_label,
                "failure",
                start.elapsed().as_secs_f64(),
            );
            state
                .metrics
                .record_engine_calculation_error(metric_label, "validation_error");
            return Err(ErrorMapper::response(
                StatusCode::UNPROCESSABLE_ENTITY,
                "VALIDATION_ERROR",
                "vedic-lineage requires 1 or 2 subjects with derived sidereal longitudes",
                None,
            ));
        }
    };

    state.metrics.record_engine_calculation_with_status(
        metric_label,
        "success",
        start.elapsed().as_secs_f64(),
    );
    Ok(Json(payload))
}

/// Free-tier monthly engine-call cap. Paid tiers are gated server-side by
/// Dodo's credit balance via the meter; this only applies to users without
/// an active Dodo customer.
const FREE_TIER_MONTHLY_LIMIT: i64 = 50;

/// The cap exists to push free users toward a paid plan, so it only applies
/// while Dodo billing is live. In `free` and `disabled` modes there is no paid
/// tier to upgrade to; per-minute/per-day rate limits still apply.
fn free_tier_quota_applies(mode: BillingMode, tier: &str) -> bool {
    mode == BillingMode::Dodo && tier == "free"
}

/// Returns Err(402) when the user has consumed their free-tier quota for the
/// current calendar month. Fails OPEN on db errors / missing repo to avoid
/// blocking paying flows on infrastructure hiccups.
pub(crate) async fn enforce_free_tier_quota(
    state: &AppState,
    user: &AuthUser,
) -> Result<(), (StatusCode, Json<ErrorResponse>)> {
    // The release mode is the ceiling, so skip the override lookup unless the
    // release opted into Dodo.
    if !free_tier_quota_applies(billing::release_billing_mode(), &user.tier) {
        return Ok(());
    }
    if !free_tier_quota_applies(billing::effective_billing_mode(state).await, &user.tier) {
        return Ok(());
    }
    let Some(repo) = state.billing_repository.as_ref() else {
        return Ok(());
    };
    let user_uuid = match uuid::Uuid::parse_str(&user.user_id) {
        Ok(u) => u,
        Err(_) => return Ok(()),
    };
    match repo.get_monthly_engine_count(user_uuid).await {
        Ok(count) if count >= FREE_TIER_MONTHLY_LIMIT => {
            billing::emit_quota_exceeded(&user.user_id, &user.tier);
            noesis_metrics::record_dodo_quota_exceeded(&user.tier);
            Err(ErrorMapper::response(
                StatusCode::PAYMENT_REQUIRED,
                "QUOTA_EXCEEDED",
                format!(
                    "Free tier limit reached ({} of {} engine calls used this month). Upgrade at /pricing for more credits.",
                    count, FREE_TIER_MONTHLY_LIMIT
                ),
                Some(serde_json::json!({
                    "tier": "free",
                    "monthly_limit": FREE_TIER_MONTHLY_LIMIT,
                    "monthly_used": count,
                    "upgrade_url": "/pricing",
                })),
            ))
        }
        Ok(_) => Ok(()),
        Err(e) => {
            tracing::warn!(error = %e, "monthly quota lookup failed; failing open");
            Ok(())
        }
    }
}

/// Fire-and-forget increment of the free-tier monthly counter. Called from
/// the success branch of engine + workflow handlers.
pub(crate) fn increment_free_tier_counter(state: &AppState, user: &AuthUser) {
    if user.tier != "free" {
        return;
    }
    let Some(repo) = state.billing_repository.clone() else {
        return;
    };
    let Ok(user_uuid) = uuid::Uuid::parse_str(&user.user_id) else {
        return;
    };
    tokio::spawn(async move {
        if let Err(e) = repo.increment_monthly_engine_count(user_uuid).await {
            tracing::warn!(error = %e, "monthly counter increment failed");
        }
    });
}

/// POST /api/v1/engines/:engine_id/calculate -- execute a single engine
#[utoipa::path(
    post,
    path = "/api/v1/engines/{engine_id}/calculate",
    tag = "engines",
    params(
        ("engine_id" = String, Path, description = "Engine identifier (e.g., 'panchanga', 'numerology', 'biorhythm')"),
    ),
    request_body = ApiEngineInput,
    responses(
        (status = 200, description = "Calculation successful", body = ApiEngineOutputResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - Insufficient consciousness phase", body = ErrorResponse),
        (status = 404, description = "Engine not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn calculate_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Path(engine_id): Path<String>,
    api_input: Result<Json<ApiEngineInput>, JsonRejection>,
) -> Result<Json<ApiEngineOutputResponse>, (StatusCode, Json<ErrorResponse>)> {
    let start = Instant::now();
    let Json(api_input) = api_input.map_err(|_| {
        ErrorMapper::response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "VALIDATION_ERROR",
            "request body does not satisfy the engine contract",
            None,
        )
    })?;
    api_input
        .validate_contract_version()
        .map_err(ErrorMapper::map)?;
    let input = api_input.normalize();

    // Validate input at the API boundary (lat/lon bounds, options size cap).
    validate_engine_input(&input)?;
    validate_focus_engine_consent(&engine_id, &input)?;

    // Per-engine permission scope (API-key principals). Checked before quota so
    // a forbidden call never consumes the caller's allowance.
    enforce_engine_scope(
        &user,
        api_key_principal.is_some(),
        &engine_id,
        "engines/calculate",
    )?;

    // Free-tier monthly cap. 402 with upgrade hint when exceeded.
    enforce_free_tier_quota(&state, &user).await?;

    // Capture input for persistence before it's moved into the engine
    let input_json = serde_json::to_value(&input).unwrap_or_default();

    // Extract birth_data for profile auto-population (before input is moved)
    let birth_data_for_profile = input.birth_data.clone();

    let mut runtime_input = inject_internal_auth_context(input, &user);
    // Authentication, never the caller-provided SDK hint, is authoritative.
    runtime_input.options.insert(
        "consciousness_level".to_string(),
        Value::from(user.consciousness_level),
    );

    let result = state
        .orchestrator
        .execute_engine(&engine_id, runtime_input, user.consciousness_level)
        .await;

    let duration_secs = start.elapsed().as_secs_f64();
    let duration_ms = duration_secs * 1000.0;
    let user_id_str = user.user_id.clone();

    billing::emit_usage_event(&user_id_str, &engine_id, &user.tier);

    match result {
        Ok(output) => {
            state.metrics.record_engine_calculation_with_status(
                &engine_id,
                "success",
                duration_secs,
            );

            increment_free_tier_counter(&state, &user);

            // Lift the bridge's reserved provenance block into the envelope now so
            // the persisted reading never carries the scaffolding key.
            let is_native = state.is_native_engine(&engine_id);
            let envelope = ApiEngineOutputResponse::from_engine_output(output, is_native);
            let output = &envelope.output;

            // Fire-and-forget: persist reading when appropriate, log usage, award XP
            if let Ok(uid) = uuid::Uuid::parse_str(&user_id_str) {
                let should_persist = should_persist_engine_output(&engine_id);
                let input_hash = format!("{:x}", Sha256::digest(input_json.to_string().as_bytes()));
                let reading = NewReading {
                    user_id: uid,
                    engine_id: engine_id.clone(),
                    workflow_id: None,
                    input_hash,
                    input_data: input_json,
                    result_data: envelope.reading_result_data(),
                    witness_prompt: Some(output.witness_prompt.clone()),
                    consciousness_level: output.consciousness_level as i16,
                    calculation_time_ms: Some(duration_ms),
                    client_event_id: None,
                    client_device_id: None,
                    device_platform: None,
                    device_app_version: None,
                };
                let readings_repo = state.readings_repository.clone();
                let usage_repo = state.usage_repository.clone();
                let user_repo = state.user_repository.clone();
                let eid = engine_id.clone();
                let bd = birth_data_for_profile.clone();
                tokio::spawn(async move {
                    if should_persist {
                        if let Some(repo) = readings_repo {
                            if let Err(e) = repo.save_reading(&reading).await {
                                tracing::warn!("Failed to persist reading: {}", e);
                            }
                        }
                    }
                    if let Some(repo) = usage_repo {
                        if let Err(e) = repo
                            .log_usage(uid, Some(&eid), None, "success", duration_ms as i32)
                            .await
                        {
                            tracing::warn!("Failed to log usage: {}", e);
                        }
                    }
                    // Auto-populate user profile from birth_data on first use
                    if let Some(ref birth_data) = bd {
                        if let Err(e) = user_repo
                            .ensure_profile_from_birth_data(
                                uid,
                                birth_data.name.as_deref(),
                                &birth_data.date,
                                birth_data.time.as_deref(),
                                birth_data.latitude,
                                birth_data.longitude,
                                &birth_data.timezone,
                            )
                            .await
                        {
                            tracing::warn!("Failed to auto-populate user profile: {}", e);
                        }
                    }
                    if let Err(e) = user_repo
                        .add_experience(uid, 10, "engine_calculation")
                        .await
                    {
                        tracing::warn!("Failed to award XP: {}", e);
                    }
                    // Auto-promote consciousness level based on reading count
                    if let Err(e) = user_repo.promote_consciousness_level(uid).await {
                        tracing::warn!("Failed to check level promotion: {}", e);
                    }
                });
            }

            Ok(Json(envelope))
        }
        Err(e) => {
            state.metrics.record_engine_calculation_with_status(
                &engine_id,
                "failure",
                duration_secs,
            );

            // Log failed usage
            if let Ok(uid) = uuid::Uuid::parse_str(&user_id_str) {
                let usage_repo = state.usage_repository.clone();
                let eid = engine_id.clone();
                tokio::spawn(async move {
                    if let Some(repo) = usage_repo {
                        let _ = repo
                            .log_usage(uid, Some(&eid), None, "failure", duration_ms as i32)
                            .await;
                    }
                });
            }

            let error_type = match &e {
                EngineError::EngineNotFound(_) => "not_found",
                EngineError::PhaseAccessDenied { .. } => "forbidden",
                EngineError::AuthError(_) => "unauthorized",
                EngineError::RateLimitExceeded => "rate_limit",
                EngineError::ValidationError(_) => "validation_error",
                _ => "internal_error",
            };

            state
                .metrics
                .record_engine_calculation_error(&engine_id, error_type);
            Err(ErrorMapper::map(e))
        }
    }
}

/// POST /api/v1/engines/face-reading/upload -- upload image and run face-reading analysis
#[utoipa::path(
    post,
    path = "/api/v1/engines/face-reading/upload",
    tag = "engines",
    request_body(content = String, content_type = "multipart/form-data", description = "Multipart form-data with file field named `file` or `image`"),
    responses(
        (status = 200, description = "Face analysis successful", body = FaceUploadResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - Insufficient consciousness phase", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn face_reading_upload_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    mut multipart: Multipart,
) -> Result<Json<FaceUploadResponse>, (StatusCode, Json<ErrorResponse>)> {
    let mut image_bytes: Option<Vec<u8>> = None;
    let mut image_mime_type = "application/octet-stream".to_string();
    let mut consent: Option<Value> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| {
        ErrorMapper::response(
            StatusCode::BAD_REQUEST,
            "INVALID_MULTIPART",
            format!("Invalid multipart payload: {}", e),
            None,
        )
    })? {
        let field_name = field.name().unwrap_or_default().to_string();
        if field_name == "file" || field_name == "image" {
            image_mime_type = field
                .content_type()
                .map(ToString::to_string)
                .unwrap_or_else(|| "application/octet-stream".to_string());
            let bytes = field.bytes().await.map_err(|e| {
                ErrorMapper::response(
                    StatusCode::BAD_REQUEST,
                    "INVALID_UPLOAD",
                    format!("Failed to read uploaded file: {}", e),
                    None,
                )
            })?;
            image_bytes = Some(bytes.to_vec());
        } else if field_name == "consent" {
            let raw = field.text().await.map_err(|e| {
                ErrorMapper::response(
                    StatusCode::BAD_REQUEST,
                    "INVALID_CONSENT",
                    format!("Failed to read consent field: {}", e),
                    None,
                )
            })?;
            consent = Some(serde_json::from_str(&raw).map_err(|_| {
                ErrorMapper::response(
                    StatusCode::BAD_REQUEST,
                    "INVALID_CONSENT",
                    "The multipart consent field must contain valid JSON.",
                    None,
                )
            })?);
        }
    }

    let image_bytes = image_bytes.ok_or_else(|| {
        ErrorMapper::response(
            StatusCode::UNPROCESSABLE_ENTITY,
            "MISSING_IMAGE_FILE",
            "No image file found. Provide multipart field named `file` or `image`.",
            None,
        )
    })?;

    require_consent_scope("face-reading", "face-image", consent.as_ref())?;
    enforce_engine_scope(
        &user,
        api_key_principal.is_some(),
        "face-reading",
        "engines/face-reading/upload",
    )?;

    let mut options = std::collections::HashMap::new();
    options.insert(
        "image_data".to_string(),
        upload_media_ref(&image_bytes, &image_mime_type, consent.as_ref()),
    );
    options.insert("consent".to_string(), consent.expect("validated above"));

    let input = EngineInput {
        birth_data: None,
        current_time: chrono::Utc::now(),
        location: None,
        precision: Precision::Standard,
        options,
    };

    let output = state
        .orchestrator
        .execute_engine("face-reading", input, user.consciousness_level)
        .await
        .map_err(ErrorMapper::map)?;

    let analysis = output
        .result
        .get("analysis")
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));

    let is_mock_data = analysis
        .get("is_mock_data")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let computation_mode = output
        .result
        .get("computation_mode")
        .and_then(Value::as_str)
        .map(str::to_string);
    let provenance = output.result.get("provenance").cloned();
    let landmark_analysis = output.result.get("landmark_analysis").cloned();

    Ok(Json(FaceUploadResponse {
        engine_id: "face-reading".to_string(),
        witness_prompt: output.witness_prompt,
        analysis,
        is_mock_data,
        computation_mode,
        backend: Some(output.metadata.backend.clone()),
        provenance,
        landmark_analysis,
    }))
}

fn upload_media_ref(image_bytes: &[u8], mime_type: &str, consent: Option<&Value>) -> Value {
    let mut media = serde_json::json!({
        "b64": base64::engine::general_purpose::STANDARD.encode(image_bytes),
        "mime_type": mime_type,
    });
    if let Some(consent) = consent {
        media["consent"] = consent.clone();
    }
    media
}

/// POST /api/v1/engines/:engine_id/validate -- validate an engine output
#[utoipa::path(
    post,
    path = "/api/v1/engines/{engine_id}/validate",
    tag = "engines",
    params(
        ("engine_id" = String, Path, description = "Engine identifier"),
    ),
    request_body = EngineOutput,
    responses(
        (status = 200, description = "Validation result", body = ValidationResult),
        (status = 404, description = "Engine not found", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn validate_handler(
    State(state): State<AppState>,
    Path(engine_id): Path<String>,
    Json(output): Json<EngineOutput>,
) -> Result<Json<noesis_core::ValidationResult>, (StatusCode, Json<ErrorResponse>)> {
    let engine = state
        .orchestrator
        .registry()
        .get(&engine_id)
        .ok_or_else(|| {
            ErrorMapper::response(
                StatusCode::NOT_FOUND,
                "ENGINE_NOT_FOUND",
                format!("Engine '{}' not found", engine_id),
                Some(serde_json::json!({ "engine_id": engine_id })),
            )
        })?;

    engine
        .validate(&output)
        .await
        .map(Json)
        .map_err(ErrorMapper::map)
}

/// GET /api/v1/engines/:engine_id/info -- engine metadata
#[utoipa::path(
    get,
    path = "/api/v1/engines/{engine_id}/info",
    tag = "engines",
    params(
        ("engine_id" = String, Path, description = "Engine identifier"),
    ),
    responses(
        (status = 200, description = "Engine information", body = EngineInfoResponse),
        (status = 404, description = "Engine not found", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn engine_info_handler(
    State(state): State<AppState>,
    Path(engine_id): Path<String>,
) -> Result<Json<EngineInfoResponse>, (StatusCode, Json<ErrorResponse>)> {
    let engine = state
        .orchestrator
        .registry()
        .get(&engine_id)
        .ok_or_else(|| {
            ErrorMapper::response(
                StatusCode::NOT_FOUND,
                "ENGINE_NOT_FOUND",
                format!("Engine '{}' not found", engine_id),
                Some(serde_json::json!({ "engine_id": engine_id })),
            )
        })?;

    Ok(Json(EngineInfoResponse {
        input_guidance: engine_requirements::requirements(&engine_id),
        engine_id: engine.engine_id().to_string(),
        engine_name: engine.engine_name().to_string(),
        required_phase: engine.required_phase(),
    }))
}

/// GET /api/v1/engines -- list all engine IDs
#[utoipa::path(
    get,
    path = "/api/v1/engines",
    tag = "engines",
    responses(
        (status = 200, description = "List of available engines", body = EngineListResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn list_engines_handler(State(state): State<AppState>) -> Json<EngineListResponse> {
    Json(EngineListResponse {
        engines: state.orchestrator.list_engines(),
    })
}

#[derive(Serialize, ToSchema)]
struct EngineCapabilitiesResponse {
    capabilities: Vec<noesis_core::contract::EngineCapability>,
    count: usize,
}

/// GET /api/v1/engines/capabilities -- contract-v1 capability discovery (API-key surface)
#[utoipa::path(
    get,
    path = "/api/v1/engines/capabilities",
    tag = "engines",
    responses(
        (status = 200, description = "Contract-v1 capability rows for native and bridge engines", body = EngineCapabilitiesResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn engine_capabilities_handler(
    State(state): State<AppState>,
) -> Json<EngineCapabilitiesResponse> {
    let capabilities = capabilities::collect_capabilities(&state).await;
    let count = capabilities.len();
    Json(EngineCapabilitiesResponse {
        capabilities,
        count,
    })
}

/// POST /api/v1/workflows/:workflow_id/execute -- execute a workflow
#[utoipa::path(
    post,
    path = "/api/v1/workflows/{workflow_id}/execute",
    tag = "workflows",
    params(
        ("workflow_id" = String, Path, description = "Workflow identifier"),
    ),
    request_body = EngineInput,
    responses(
        (status = 200, description = "Workflow execution successful", body = ApiWorkflowResultResponse),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden - Insufficient consciousness phase", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn workflow_execute_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Path(workflow_id): Path<String>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(state, user, api_key_principal.is_some(), workflow_id, input).await
}

async fn execute_workflow_by_id(
    state: AppState,
    user: AuthUser,
    is_api_key: bool,
    workflow_id: String,
    input: EngineInput,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    let start = Instant::now();

    // Validate input at the API boundary (lat/lon bounds, options size cap).
    validate_engine_input(&input)?;

    // Per-engine permission scope for every engine the workflow composes.
    if let Some(definition) = state.orchestrator.get_workflow(&workflow_id) {
        for engine_id in definition.engine_ids.clone() {
            enforce_engine_scope(&user, is_api_key, &engine_id, "workflows/execute")?;
        }
    }

    // Free-tier monthly cap.
    enforce_free_tier_quota(&state, &user).await?;

    // Capture input for persistence before it's moved into the workflow
    let input_json = serde_json::to_value(&input).unwrap_or_default();
    let birth_data_for_profile = input.birth_data.clone();

    let runtime_input = inject_internal_auth_context(input, &user);

    // Execute workflow with user's consciousness level
    let result = state
        .orchestrator
        .execute_workflow(&workflow_id, runtime_input, user.consciousness_level)
        .await;

    let duration_secs = start.elapsed().as_secs_f64();
    let duration_ms = duration_secs * 1000.0;
    let user_id_str = user.user_id.clone();

    // Use workflow_id prefixed to distinguish from engine calculations
    let workflow_label = format!("workflow:{}", workflow_id);

    billing::emit_usage_event(&user_id_str, &workflow_label, &user.tier);

    match result {
        Ok(mut workflow_result) => {
            state.metrics.record_engine_calculation_with_status(
                &workflow_label,
                "success",
                duration_secs,
            );
            let provenance = strip_workflow_contract_provenance(&mut workflow_result, |id| {
                state.is_native_engine(id)
            });

            increment_free_tier_counter(&state, &user);

            // Fire-and-forget: persist reading, log usage, award XP (25 for workflow)
            if let Ok(uid) = uuid::Uuid::parse_str(&user_id_str) {
                let input_hash = format!("{:x}", Sha256::digest(input_json.to_string().as_bytes()));
                let reading = NewReading {
                    user_id: uid,
                    engine_id: format!("workflow:{}", workflow_id),
                    workflow_id: Some(workflow_id.clone()),
                    input_hash,
                    input_data: input_json,
                    result_data: workflow_reading_result_data(&workflow_result, &provenance),
                    witness_prompt: None,
                    consciousness_level: user.consciousness_level as i16,
                    calculation_time_ms: Some(duration_ms),
                    client_event_id: None,
                    client_device_id: None,
                    device_platform: None,
                    device_app_version: None,
                };
                let readings_repo = state.readings_repository.clone();
                let usage_repo = state.usage_repository.clone();
                let user_repo = state.user_repository.clone();
                let wid = workflow_id.clone();
                let bd = birth_data_for_profile.clone();
                tokio::spawn(async move {
                    if let Some(repo) = readings_repo {
                        if let Err(e) = repo.save_reading(&reading).await {
                            tracing::warn!("Failed to persist workflow reading: {}", e);
                        }
                    }
                    if let Some(repo) = usage_repo {
                        if let Err(e) = repo
                            .log_usage(uid, None, Some(&wid), "success", duration_ms as i32)
                            .await
                        {
                            tracing::warn!("Failed to log workflow usage: {}", e);
                        }
                    }
                    // Auto-populate user profile from birth_data on first use
                    if let Some(ref birth_data) = bd {
                        if let Err(e) = user_repo
                            .ensure_profile_from_birth_data(
                                uid,
                                birth_data.name.as_deref(),
                                &birth_data.date,
                                birth_data.time.as_deref(),
                                birth_data.latitude,
                                birth_data.longitude,
                                &birth_data.timezone,
                            )
                            .await
                        {
                            tracing::warn!("Failed to auto-populate user profile: {}", e);
                        }
                    }
                    if let Err(e) = user_repo
                        .add_experience(uid, 25, "workflow_execution")
                        .await
                    {
                        tracing::warn!("Failed to award workflow XP: {}", e);
                    }
                    // Auto-promote consciousness level based on reading count
                    if let Err(e) = user_repo.promote_consciousness_level(uid).await {
                        tracing::warn!("Failed to check level promotion: {}", e);
                    }
                });
            }

            Ok(Json(ApiWorkflowResultResponse::new(
                workflow_result,
                provenance,
            )))
        }
        Err(e) => {
            state.metrics.record_engine_calculation_with_status(
                &workflow_label,
                "failure",
                duration_secs,
            );

            // Log failed usage
            if let Ok(uid) = uuid::Uuid::parse_str(&user_id_str) {
                let usage_repo = state.usage_repository.clone();
                let wid = workflow_id.clone();
                tokio::spawn(async move {
                    if let Some(repo) = usage_repo {
                        let _ = repo
                            .log_usage(uid, None, Some(&wid), "failure", duration_ms as i32)
                            .await;
                    }
                });
            }

            let error_type = match &e {
                EngineError::WorkflowNotFound(_) => "not_found",
                EngineError::PhaseAccessDenied { .. } => "forbidden",
                EngineError::AuthError(_) => "unauthorized",
                EngineError::RateLimitExceeded => "rate_limit",
                EngineError::ValidationError(_) => "validation_error",
                _ => "internal_error",
            };

            state
                .metrics
                .record_engine_calculation_error(&workflow_label, error_type);
            Err(ErrorMapper::map(e))
        }
    }
}

/// POST /api/v1/workflows/birth-blueprint/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/birth-blueprint/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Birth Blueprint workflow result", body = BirthBlueprintWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn birth_blueprint_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "birth-blueprint".to_string(),
        input,
    )
    .await
}

/// POST /api/v1/workflows/daily-practice/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/daily-practice/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Daily Practice workflow result", body = DailyPracticeWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn daily_practice_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "daily-practice".to_string(),
        input,
    )
    .await
}

/// POST /api/v1/workflows/decision-support/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/decision-support/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Decision Support workflow result", body = DecisionSupportWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn decision_support_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "decision-support".to_string(),
        input,
    )
    .await
}

/// POST /api/v1/workflows/self-inquiry/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/self-inquiry/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Self Inquiry workflow result", body = SelfInquiryWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn self_inquiry_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "self-inquiry".to_string(),
        input,
    )
    .await
}

/// POST /api/v1/workflows/creative-expression/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/creative-expression/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Creative Expression workflow result", body = CreativeExpressionWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn creative_expression_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "creative-expression".to_string(),
        input,
    )
    .await
}

/// POST /api/v1/workflows/full-spectrum/execute -- workflow-specific OpenAPI shape
#[utoipa::path(
    post,
    path = "/api/v1/workflows/full-spectrum/execute",
    tag = "workflows",
    request_body = EngineInput,
    responses(
        (status = 200, description = "Full Spectrum workflow result", body = FullSpectrumWorkflowResultSchema),
        (status = 401, description = "Unauthorized", body = ErrorResponse),
        (status = 403, description = "Forbidden", body = ErrorResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
        (status = 422, description = "Validation error", body = ErrorResponse),
        (status = 429, description = "Rate limit exceeded", body = ErrorResponse),
    ),
    security(("bearer_auth" = []), ("api_key" = []))
)]
#[allow(dead_code)]
async fn full_spectrum_execute_doc(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(input): Json<EngineInput>,
) -> Result<Json<ApiWorkflowResultResponse>, (StatusCode, Json<ErrorResponse>)> {
    execute_workflow_by_id(
        state,
        user,
        api_key_principal.is_some(),
        "full-spectrum".to_string(),
        input,
    )
    .await
}

/// GET /api/v1/workflows -- list all workflow IDs
#[utoipa::path(
    get,
    path = "/api/v1/workflows",
    tag = "workflows",
    responses(
        (status = 200, description = "List of available workflows", body = WorkflowListResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn list_workflows_handler(State(state): State<AppState>) -> Json<WorkflowListResponse> {
    let workflows = state
        .orchestrator
        .list_workflows()
        .iter()
        .map(|w| WorkflowSummary {
            id: w.id.clone(),
            name: w.name.clone(),
            description: w.description.clone(),
            engine_count: w.engine_ids.len(),
        })
        .collect();

    Json(WorkflowListResponse { workflows })
}

/// GET /api/v1/workflows/:workflow_id/info -- workflow definition details
#[utoipa::path(
    get,
    path = "/api/v1/workflows/{workflow_id}/info",
    tag = "workflows",
    params(
        ("workflow_id" = String, Path, description = "Workflow identifier"),
    ),
    responses(
        (status = 200, description = "Workflow information", body = WorkflowInfoResponse),
        (status = 404, description = "Workflow not found", body = ErrorResponse),
    ),
    security(
        ("bearer_auth" = []),
        ("api_key" = [])
    )
)]
async fn workflow_info_handler(
    State(state): State<AppState>,
    Path(workflow_id): Path<String>,
) -> Result<Json<WorkflowInfoResponse>, (StatusCode, Json<ErrorResponse>)> {
    let workflow = state
        .orchestrator
        .get_workflow(&workflow_id)
        .ok_or_else(|| {
            ErrorMapper::response(
                StatusCode::NOT_FOUND,
                "WORKFLOW_NOT_FOUND",
                format!("Workflow '{}' not found", workflow_id),
                Some(serde_json::json!({ "workflow_id": workflow_id })),
            )
        })?;

    Ok(Json(WorkflowInfoResponse {
        id: workflow.id.clone(),
        name: workflow.name.clone(),
        description: workflow.description.clone(),
        engine_ids: workflow.engine_ids.clone(),
    }))
}

// ---------------------------------------------------------------------------
// Readings / history handlers
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct ReadingsQuery {
    engine_id: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Serialize)]
struct ReadingsListResponse {
    readings: Vec<noesis_data::models::reading::Reading>,
    total: i64,
    limit: i64,
    offset: i64,
}

#[derive(Serialize)]
struct ReadingsStatsEntry {
    engine_id: String,
    count: i64,
}

#[derive(Serialize)]
struct ReadingsStatsResponse {
    stats: Vec<ReadingsStatsEntry>,
    total: i64,
}

/// GET /api/v1/readings -- paginated list of user's readings
async fn list_readings_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    axum::extract::Query(params): axum::extract::Query<ReadingsQuery>,
) -> Result<Json<ReadingsListResponse>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.readings_repository.as_ref().ok_or_else(|| {
        ErrorMapper::response(
            StatusCode::SERVICE_UNAVAILABLE,
            "DB_UNAVAILABLE",
            "Database not available",
            None,
        )
    })?;

    let uid = uuid::Uuid::parse_str(&user.user_id).map_err(|_| {
        ErrorMapper::response(
            StatusCode::BAD_REQUEST,
            "INVALID_USER_ID",
            "Invalid user ID",
            None,
        )
    })?;

    let limit = params.limit.unwrap_or(20).min(100);
    let offset = params.offset.unwrap_or(0);
    let engine_filter = params.engine_id.as_deref();

    let readings = repo
        .list_readings(uid, engine_filter, limit, offset)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch readings: {}", e);
            ErrorMapper::response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "DB_ERROR",
                "Failed to fetch readings",
                None,
            )
        })?;

    let total = repo.count_readings(uid, engine_filter).await.map_err(|e| {
        tracing::error!("Failed to count readings: {}", e);
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_ERROR",
            "Failed to count readings",
            None,
        )
    })?;

    Ok(Json(ReadingsListResponse {
        readings,
        total,
        limit,
        offset,
    }))
}

/// GET /api/v1/readings/:reading_id -- single reading (user-scoped)
async fn get_reading_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(reading_id): Path<uuid::Uuid>,
) -> Result<Json<noesis_data::models::reading::Reading>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.readings_repository.as_ref().ok_or_else(|| {
        ErrorMapper::response(
            StatusCode::SERVICE_UNAVAILABLE,
            "DB_UNAVAILABLE",
            "Database not available",
            None,
        )
    })?;

    let uid = uuid::Uuid::parse_str(&user.user_id).map_err(|_| {
        ErrorMapper::response(
            StatusCode::BAD_REQUEST,
            "INVALID_USER_ID",
            "Invalid user ID",
            None,
        )
    })?;

    let reading = repo.get_reading(reading_id, uid).await.map_err(|e| {
        tracing::error!("Failed to fetch reading: {}", e);
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_ERROR",
            "Failed to fetch reading",
            None,
        )
    })?;

    reading
        .ok_or_else(|| {
            ErrorMapper::response(
                StatusCode::NOT_FOUND,
                "READING_NOT_FOUND",
                "Reading not found",
                Some(serde_json::json!({ "reading_id": reading_id })),
            )
        })
        .map(Json)
}

/// GET /api/v1/readings/stats -- count of readings per engine
async fn readings_stats_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> Result<Json<ReadingsStatsResponse>, (StatusCode, Json<ErrorResponse>)> {
    let repo = state.readings_repository.as_ref().ok_or_else(|| {
        ErrorMapper::response(
            StatusCode::SERVICE_UNAVAILABLE,
            "DB_UNAVAILABLE",
            "Database not available",
            None,
        )
    })?;

    let uid = uuid::Uuid::parse_str(&user.user_id).map_err(|_| {
        ErrorMapper::response(
            StatusCode::BAD_REQUEST,
            "INVALID_USER_ID",
            "Invalid user ID",
            None,
        )
    })?;

    // Get total count
    let total = repo.count_readings(uid, None).await.map_err(|e| {
        tracing::error!("Failed to count readings: {}", e);
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_ERROR",
            "Failed to count readings",
            None,
        )
    })?;

    // Get per-engine stats
    let rows = repo.count_by_engine(uid).await.map_err(|e| {
        tracing::error!("Failed to fetch stats: {}", e);
        ErrorMapper::response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "DB_ERROR",
            "Failed to fetch stats",
            None,
        )
    })?;

    let stats = rows
        .into_iter()
        .map(|(engine_id, count)| ReadingsStatsEntry { engine_id, count })
        .collect();

    Ok(Json(ReadingsStatsResponse { stats, total }))
}

// ---------------------------------------------------------------------------
// Legacy API handlers (backward compatibility with old Selemene API)
// ---------------------------------------------------------------------------

/// Legacy request format for Panchanga calculations from old Selemene API
#[derive(Deserialize)]
struct LegacyPanchangaRequest {
    date: String,         // YYYY-MM-DD
    time: Option<String>, // HH:MM
    latitude: f64,
    longitude: f64,
    timezone: String,
    #[serde(default)]
    name: Option<String>,
}

/// Legacy response format for Panchanga calculations
#[derive(Serialize)]
struct LegacyPanchangaResponse {
    // Preserve exact field names from old Selemene API
    tithi_index: u8,
    tithi_name: String,
    tithi_value: f64,
    nakshatra_index: u8,
    nakshatra_name: String,
    nakshatra_value: f64,
    yoga_index: u8,
    yoga_name: String,
    yoga_value: f64,
    karana_index: u8,
    karana_name: String,
    karana_value: f64,
    vara_index: u8,
    vara_name: String,
    solar_longitude: f64,
    lunar_longitude: f64,
    julian_day: f64,
    // Additive provenance fields (#1191).
    position_source: Option<String>,
    birth_time_assumed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    assumed_birth_time: Option<String>,
    vara_basis: Option<String>,
    ayanamsa_degrees: Option<f64>,
}

/// POST /api/legacy/panchanga/calculate -- backward compatible Panchanga endpoint
async fn legacy_panchanga_handler(
    State(state): State<AppState>,
    auth_user: Option<Extension<AuthUser>>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(request): Json<LegacyPanchangaRequest>,
) -> Result<Json<LegacyPanchangaResponse>, (StatusCode, Json<ErrorResponse>)> {
    if let Some(Extension(user)) = auth_user.as_ref() {
        enforce_engine_scope(
            user,
            api_key_principal.is_some(),
            "panchanga",
            "panchanga/calculate",
        )?;
    }
    // Convert legacy request to new EngineInput format
    let input = EngineInput {
        birth_data: Some(noesis_core::BirthData {
            name: request.name,
            date: request.date,
            time: request.time,
            latitude: request.latitude,
            longitude: request.longitude,
            timezone: request.timezone,
        }),
        current_time: chrono::Utc::now(),
        location: Some(noesis_core::Coordinates {
            latitude: request.latitude,
            longitude: request.longitude,
            altitude: None,
        }),
        precision: noesis_core::Precision::Standard,
        options: std::collections::HashMap::new(),
    };

    // Execute Panchanga engine through orchestrator
    let output = state
        .orchestrator
        .execute_engine("panchanga", input, 0)
        .await
        .map_err(ErrorMapper::map)?;

    // Extract PanchangaResult from engine output
    let panchanga_result: serde_json::Value = output.result;

    // Convert to legacy response format
    let legacy_response = LegacyPanchangaResponse {
        tithi_index: panchanga_result["tithi_index"].as_u64().unwrap_or(0) as u8,
        tithi_name: panchanga_result["tithi_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        tithi_value: panchanga_result["tithi_value"].as_f64().unwrap_or(0.0),
        nakshatra_index: panchanga_result["nakshatra_index"].as_u64().unwrap_or(0) as u8,
        nakshatra_name: panchanga_result["nakshatra_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        nakshatra_value: panchanga_result["nakshatra_value"].as_f64().unwrap_or(0.0),
        yoga_index: panchanga_result["yoga_index"].as_u64().unwrap_or(0) as u8,
        yoga_name: panchanga_result["yoga_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        yoga_value: panchanga_result["yoga_value"].as_f64().unwrap_or(0.0),
        karana_index: panchanga_result["karana_index"].as_u64().unwrap_or(0) as u8,
        karana_name: panchanga_result["karana_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        karana_value: panchanga_result["karana_value"].as_f64().unwrap_or(0.0),
        vara_index: panchanga_result["vara_index"].as_u64().unwrap_or(0) as u8,
        vara_name: panchanga_result["vara_name"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        solar_longitude: panchanga_result["solar_longitude"].as_f64().unwrap_or(0.0),
        lunar_longitude: panchanga_result["lunar_longitude"].as_f64().unwrap_or(0.0),
        julian_day: panchanga_result["julian_day"].as_f64().unwrap_or(0.0),
        position_source: panchanga_result["position_source"]
            .as_str()
            .map(str::to_string),
        birth_time_assumed: panchanga_result["birth_time_assumed"]
            .as_bool()
            .unwrap_or(false),
        assumed_birth_time: panchanga_result["assumed_birth_time"]
            .as_str()
            .map(str::to_string),
        vara_basis: panchanga_result["vara_basis"].as_str().map(str::to_string),
        ayanamsa_degrees: panchanga_result["ayanamsa_degrees"].as_f64(),
    };

    Ok(Json(legacy_response))
}

/// Legacy request format for Ghati time queries
#[derive(Deserialize)]
struct LegacyGhatiRequest {
    #[serde(default)]
    latitude: Option<f64>,
    #[serde(default)]
    longitude: Option<f64>,
}

/// Legacy response format for Ghati time
#[derive(Serialize)]
struct LegacyGhatiResponse {
    ghati: u8,
    pala: u8,
    vipala: u8,
    utc_timestamp: String,
}

/// GET /api/legacy/ghati/current -- backward compatible current Ghati time endpoint
async fn legacy_ghati_current_handler(
    State(state): State<AppState>,
    auth_user: Option<Extension<AuthUser>>,
    api_key_principal: Option<Extension<ApiKeyPrincipal>>,
    Json(request): Json<LegacyGhatiRequest>,
) -> Result<Json<LegacyGhatiResponse>, (StatusCode, Json<ErrorResponse>)> {
    if let Some(Extension(user)) = auth_user.as_ref() {
        enforce_engine_scope(
            user,
            api_key_principal.is_some(),
            "panchanga",
            "ghati/current",
        )?;
    }
    // Default to Bangalore coordinates if not provided
    let latitude = request.latitude.unwrap_or(12.9716);
    let longitude = request.longitude.unwrap_or(77.5946);

    // Build input for Panchanga calculation (current time)
    let now = chrono::Utc::now();
    let input = EngineInput {
        birth_data: Some(noesis_core::BirthData {
            name: None,
            date: now.format("%Y-%m-%d").to_string(),
            time: Some(now.format("%H:%M").to_string()),
            latitude,
            longitude,
            timezone: "UTC".to_string(),
        }),
        current_time: now,
        location: Some(noesis_core::Coordinates {
            latitude,
            longitude,
            altitude: None,
        }),
        precision: noesis_core::Precision::Standard,
        options: std::collections::HashMap::new(),
    };

    // Execute Panchanga engine to get current time data
    let output = state
        .orchestrator
        .execute_engine("panchanga", input, 0)
        .await
        .map_err(ErrorMapper::map)?;

    // Extract tithi value to calculate ghati time
    // In Vedic time, 1 day = 60 ghatis, 1 ghati = 24 minutes
    let panchanga_result: serde_json::Value = output.result;
    let _tithi_value = panchanga_result["tithi_value"].as_f64().unwrap_or(0.0);

    // Calculate ghati from time of day (simplified - using hour of day)
    let hour_of_day = now.hour() as f64 + (now.minute() as f64 / 60.0);
    let ghati_value = (hour_of_day / 24.0) * 60.0;

    let ghati = ghati_value.floor() as u8;
    let pala = ((ghati_value.fract() * 60.0).floor()) as u8;
    let vipala = ((ghati_value.fract() * 60.0).fract() * 60.0).floor() as u8;

    Ok(Json(LegacyGhatiResponse {
        ghati,
        pala,
        vipala,
        utc_timestamp: now.to_rfc3339(),
    }))
}

// ---------------------------------------------------------------------------
// Application state builder
// ---------------------------------------------------------------------------

async fn build_runtime_orchestrator_and_bridge(
) -> (WorkflowOrchestrator, Arc<noesis_bridge::BridgeManager>) {
    let mut orchestrator = WorkflowOrchestrator::new();
    orchestrator.register_native_runtime_engines();

    let bridge_manager = Arc::new(noesis_bridge::BridgeManager::from_env());

    // Always register TS engines so they appear in the API regardless of
    // connectivity during startup. They will return a BridgeError if called
    // while the TS server is down.
    for engine in bridge_manager.engines() {
        orchestrator.register_engine(engine);
    }

    let mut ts_connected = false;

    // Optional connectivity check for logging status
    for attempt in 1..=3 {
        if bridge_manager.is_available().await {
            tracing::info!("TS engines verified at {}", bridge_manager.base_url());
            ts_connected = true;
            break;
        }

        if attempt < 3 {
            tracing::info!(
                "Checking TS engine connectivity at {} (attempt {}/3)...",
                bridge_manager.base_url(),
                attempt
            );
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }

    if !ts_connected {
        tracing::warn!(
            "TS engines registered but unreachable at {} - they will appear in API but return errors if used",
            bridge_manager.base_url()
        );
    }

    log_workflow_registry_parity(&orchestrator);

    (orchestrator, bridge_manager)
}

/// Upper bound on each startup probe of the database (see `build_app_state`).
/// Startup may wait longer than a request, so this is independent of
/// `DATABASE_ACQUIRE_TIMEOUT_MS`.
const STARTUP_DB_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Request-path acquire timeout: how long a handler waits for a pooled
/// connection (including opening one) before the database call fails.
/// Configured by `DATABASE_ACQUIRE_TIMEOUT_MS` (default 3000).
fn db_acquire_timeout() -> Duration {
    noesis_data::database_acquire_timeout()
}

/// Pool options shared by every request-serving pool, so an unreachable
/// database fails requests within `DATABASE_ACQUIRE_TIMEOUT_MS` instead of
/// sqlx's 30 s default. Outcomes are unchanged: only how long a failing
/// acquire waits.
fn request_pool_options(max_connections: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(db_acquire_timeout())
}

/// Build the default `AppState` with all engines registered.
///
/// # Arguments
/// * `config` - API configuration with JWT secret, Redis URL, cache settings, etc.
///
/// # Returns
/// Configured `AppState` with orchestrator, cache, auth, and metrics
/// Arm the daily-field scheduler (05:30 IST) on a built application state.
pub fn spawn_daily_field_scheduler(state: AppState) {
    handlers::daily::spawn_scheduler(state);
}

pub async fn build_app_state(config: &ApiConfig) -> AppState {
    // -- Orchestrator with engines --
    let (mut orchestrator, bridge_manager) = build_runtime_orchestrator_and_bridge().await;

    // -- Cache --
    let redis_url = config.redis_url.clone().unwrap_or_default();
    let cache = CacheManager::new(
        redis_url,                 // Redis URL from config
        100,                       // L1: 100 MB
        Duration::from_secs(3600), // L2 TTL: 1 hour
        false,                     // L3 disabled
    );

    // -- Database (optional — server runs in degraded mode without it) --
    //
    // Railway Postgres (and other external pooled Postgres services) use
    // PgBouncer in transaction mode, which conflicts with SQLx prepared
    // statement caching. Disable the cache to avoid:
    //   "prepared statement 'sqlx_s_N' already exists"
    let pool = if let Some(ref db_url) = config.database_url {
        let connect_options: PgConnectOptions = db_url
            .parse::<PgConnectOptions>()
            .map(|opts| opts.statement_cache_capacity(0))
            .unwrap_or_else(|e| {
                tracing::warn!("Failed to parse DATABASE_URL ({}), using as-is", e);
                PgConnectOptions::new()
            });

        // Retry the startup DB probe to handle transient pooler unavailability.
        // Uses 3 attempts with exponential back-off (2s -> 4s) before giving up.
        //
        // The probe is a standalone connection with its own startup bound, so
        // a slow cold start is tolerated here without lengthening the pool's
        // request-path acquire timeout (`DATABASE_ACQUIRE_TIMEOUT_MS`).
        const MAX_ATTEMPTS: u32 = 3;
        let mut pool_result: Option<sqlx::PgPool> = None;
        for attempt in 1..=MAX_ATTEMPTS {
            match tokio::time::timeout(
                STARTUP_DB_CONNECT_TIMEOUT,
                <sqlx::PgConnection as sqlx::Connection>::connect_with(&connect_options),
            )
            .await
            {
                Ok(Ok(probe)) => {
                    let _ = sqlx::Connection::close(probe).await;
                    tracing::info!(
                        acquire_timeout_ms = db_acquire_timeout().as_millis() as u64,
                        "Database pool connected (attempt {}/{})",
                        attempt,
                        MAX_ATTEMPTS
                    );
                    pool_result = Some(
                        request_pool_options(5)
                            .idle_timeout(Duration::from_secs(300)) // drop idle conns after 5min
                            .test_before_acquire(true) // health-check stale conns
                            .connect_lazy_with(connect_options.clone()),
                    );
                    break;
                }
                Ok(Err(ref e)) if attempt < MAX_ATTEMPTS => {
                    let delay = Duration::from_secs(2u64.pow(attempt));
                    tracing::warn!(
                        "Database connection attempt {}/{} failed: {} - retrying in {}s",
                        attempt,
                        MAX_ATTEMPTS,
                        e,
                        delay.as_secs()
                    );
                    tokio::time::sleep(delay).await;
                }
                Ok(Err(e)) => {
                    tracing::warn!("Database connection failed (running without DB): {}", e);
                }
                Err(_) if attempt < MAX_ATTEMPTS => {
                    let delay = Duration::from_secs(2u64.pow(attempt));
                    tracing::warn!(
                        "Database connection attempt {}/{} timed out - retrying in {}s",
                        attempt,
                        MAX_ATTEMPTS,
                        delay.as_secs()
                    );
                    tokio::time::sleep(delay).await;
                }
                Err(_) => {
                    tracing::warn!(
                        "Database connection timed out after {}s (running without DB)",
                        STARTUP_DB_CONNECT_TIMEOUT.as_secs()
                    );
                }
            }
        }
        pool_result
    } else {
        tracing::warn!("No DATABASE_URL configured — auth endpoints unavailable");
        None
    };

    if let Some(ref db_pool) = pool {
        orchestrator.register_engine(Arc::new(noesis_orchestrator::BiofieldCaptureEngine::new(
            db_pool.clone(),
        )));
    }

    // -- Auth (Postgres-backed API key validation, or degraded without DB) --
    let auth = AuthService::with_pool(config.jwt_secret.clone(), pool.clone());

    // -- Persistence repos (only available when DB is connected) --
    let db_available = pool.is_some();
    let admin_repository = pool
        .as_ref()
        .map(|p| Arc::new(AdminRepository::new(p.clone())));
    let billing_repository = pool
        .as_ref()
        .map(|p| Arc::new(BillingRepository::new(p.clone())));

    // Reset first so test/app-state construction cannot leak an emitter from a
    // previous Dodo-enabled instance into free or disabled mode.
    billing::reset_billing_emitter();
    // Install the Dodo Payments outbound emitter only when Dodo is explicitly
    // selected and credentials + DB are both available.
    if config.billing_mode() == BillingMode::Dodo {
        if let (Some(api_key), Some(env_mode), Some(repo)) = (
            config.dodo_payments_api_key.as_ref(),
            config.dodo_payments_env.as_ref(),
            billing_repository.as_ref(),
        ) {
            let api_base = if env_mode == "live" {
                "https://live.dodopayments.com"
            } else {
                "https://test.dodopayments.com"
            };
            let emitter = DodoWebhookEmitter::new(api_key, api_base).with_repository(repo.clone());
            billing::set_billing_emitter(Arc::new(emitter));
            tracing::info!(env_mode = %env_mode, "Dodo billing emitter installed");
        }
    } else {
        tracing::info!(
            mode = config.billing_mode().as_str(),
            "Dodo billing emitter not installed; payment usage events are no-op"
        );
    }
    let biofield_repository = pool
        .as_ref()
        .map(|p| Arc::new(BiofieldRepository::new(p.clone())));
    let readings_repository = pool
        .as_ref()
        .map(|p| Arc::new(ReadingsRepository::new(p.clone())));
    let usage_repository = pool
        .as_ref()
        .map(|p| Arc::new(UsageRepository::new(p.clone())));

    // Ensure usage_log partitions exist for the next 3 months.
    // Idempotent — safe on every startup; prevents the 2027 partition cliff.
    if let Some(ref db_pool) = pool {
        match sqlx::query("SELECT ensure_usage_log_partitions(3)")
            .execute(db_pool)
            .await
        {
            Ok(_) => tracing::info!("usage_log partitions ensured for next 3 months"),
            Err(e) => {
                tracing::warn!(error = %e, "Failed to ensure usage_log partitions — continuing startup")
            }
        }
    }

    let user_repository = Arc::new(UserRepository::new(pool.unwrap_or_else(|| {
        // Create a lazy pool with a dummy URL — queries will fail at runtime,
        // but the server can still boot and serve non-DB endpoints.
        request_pool_options(1)
            .connect_lazy("postgres://localhost/noesis_unavailable")
            .expect("Failed to create placeholder pool")
    })));

    let cf_access_validator = match (
        config.cf_access_issuer.as_ref(),
        config.cf_access_audience.as_ref(),
    ) {
        (Some(issuer), Some(audience)) => Some(Arc::new(crate::cf_access::CfAccessValidator::new(
            issuer.clone(),
            audience.clone(),
        ))),
        _ => None,
    };

    // -- Metrics --
    let metrics = shared_metrics();

    // -- Swiss Ephemeris path + checksums --
    let ephemeris_dir = init_swiss_ephemeris();
    let ephemeris_checksums = Arc::new(compute_ephemeris_checksums(&ephemeris_dir));
    tracing::info!(
        "Computed SHA256 checksums for {} ephemeris file(s)",
        ephemeris_checksums.len()
    );

    AppState {
        orchestrator: Arc::new(orchestrator),
        bridge_manager,
        workflow_registry: Some(Arc::new(WorkflowRegistry::new())),
        cache: Arc::new(cache),
        auth: Arc::new(auth),
        metrics,
        user_repository,
        admin_repository,
        billing_repository,
        biofield_repository,
        readings_repository,
        usage_repository,
        startup_time: Instant::now(),
        db_available,
        cf_access_validator,
        cf_dev_bypass_token: config.cf_dev_bypass_token.clone(),
        ephemeris_checksums,
    }
}

/// Build `AppState` but create the PostgreSQL pool lazily (no network connection during init).
///
/// This is primarily intended for integration/E2E tests that don't exercise DB-backed
/// endpoints but still need a fully constructed `AppState`.
pub async fn build_app_state_lazy_db(config: &ApiConfig) -> AppState {
    // -- Orchestrator with engines --
    let (mut orchestrator, bridge_manager) = build_runtime_orchestrator_and_bridge().await;

    // -- Cache --
    let redis_url = config.redis_url.clone().unwrap_or_default();
    let cache = CacheManager::new(
        redis_url,                 // Redis URL from config
        100,                       // L1: 100 MB
        Duration::from_secs(3600), // L2 TTL: 1 hour
        false,                     // L3 disabled
    );

    // -- Database (lazy pool, optional) --
    let pool = config.database_url.as_ref().map(|db_url| {
        request_pool_options(5)
            .connect_lazy(db_url)
            .expect("Failed to create lazy database pool")
    });

    if let Some(ref db_pool) = pool {
        orchestrator.register_engine(Arc::new(noesis_orchestrator::BiofieldCaptureEngine::new(
            db_pool.clone(),
        )));
    }

    // -- Auth (lazy Postgres-backed API key validation, or degraded without DB) --
    let auth = AuthService::with_pool(config.jwt_secret.clone(), pool.clone());

    // -- Persistence repos (only available when DB is configured) --
    let db_available = pool.is_some();
    let admin_repository = pool
        .as_ref()
        .map(|p| Arc::new(AdminRepository::new(p.clone())));
    let billing_repository = pool
        .as_ref()
        .map(|p| Arc::new(BillingRepository::new(p.clone())));

    billing::reset_billing_emitter();
    // Dodo is opt-in even when credentials happen to be present in the
    // environment. This keeps lazy test/app state truthful in free mode.
    if config.billing_mode() == BillingMode::Dodo {
        if let (Some(api_key), Some(env_mode), Some(repo)) = (
            config.dodo_payments_api_key.as_ref(),
            config.dodo_payments_env.as_ref(),
            billing_repository.as_ref(),
        ) {
            let api_base = if env_mode == "live" {
                "https://live.dodopayments.com"
            } else {
                "https://test.dodopayments.com"
            };
            let emitter = DodoWebhookEmitter::new(api_key, api_base).with_repository(repo.clone());
            billing::set_billing_emitter(Arc::new(emitter));
            tracing::info!(env_mode = %env_mode, "Dodo billing emitter installed");
        }
    } else {
        tracing::info!(
            mode = config.billing_mode().as_str(),
            "Dodo billing emitter not installed; payment usage events are no-op"
        );
    }
    let biofield_repository = pool
        .as_ref()
        .map(|p| Arc::new(BiofieldRepository::new(p.clone())));
    let readings_repository = pool
        .as_ref()
        .map(|p| Arc::new(ReadingsRepository::new(p.clone())));
    let usage_repository = pool
        .as_ref()
        .map(|p| Arc::new(UsageRepository::new(p.clone())));

    let user_repository = Arc::new(UserRepository::new(pool.unwrap_or_else(|| {
        request_pool_options(1)
            .connect_lazy("postgres://localhost/noesis_unavailable")
            .expect("Failed to create placeholder pool")
    })));

    let cf_access_validator = match (
        config.cf_access_issuer.as_ref(),
        config.cf_access_audience.as_ref(),
    ) {
        (Some(issuer), Some(audience)) => Some(Arc::new(crate::cf_access::CfAccessValidator::new(
            issuer.clone(),
            audience.clone(),
        ))),
        _ => None,
    };

    // -- Metrics --
    let metrics = shared_metrics();

    // -- Swiss Ephemeris path + checksums --
    let ephemeris_dir = init_swiss_ephemeris();
    let ephemeris_checksums = Arc::new(compute_ephemeris_checksums(&ephemeris_dir));

    AppState {
        orchestrator: Arc::new(orchestrator),
        bridge_manager,
        workflow_registry: Some(Arc::new(WorkflowRegistry::new())),
        cache: Arc::new(cache),
        auth: Arc::new(auth),
        metrics,
        user_repository,
        admin_repository,
        billing_repository,
        biofield_repository,
        readings_repository,
        usage_repository,
        startup_time: Instant::now(),
        db_available,
        cf_access_validator,
        cf_dev_bypass_token: config.cf_dev_bypass_token.clone(),
        ephemeris_checksums,
    }
}

#[cfg(test)]
mod free_tier_quota_tests {
    use super::*;

    #[test]
    fn quota_applies_only_to_free_users_under_dodo() {
        assert!(free_tier_quota_applies(BillingMode::Dodo, "free"));
        assert!(!free_tier_quota_applies(BillingMode::Dodo, "premium"));
    }

    #[test]
    fn quota_never_applies_without_a_paid_tier() {
        for mode in [BillingMode::Free, BillingMode::Disabled] {
            for tier in ["free", "basic", "premium", "enterprise"] {
                assert!(!free_tier_quota_applies(mode, tier), "{mode:?}/{tier}");
            }
        }
    }
}

#[cfg(test)]
mod checksum_tests {
    use super::*;

    #[test]
    fn nonexistent_dir_returns_empty_map() {
        let map = compute_ephemeris_checksums("/tmp/no_such_dir_xyzabc");
        assert!(map.is_empty());
    }

    #[test]
    fn non_se1_files_are_ignored() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("readme.txt"), b"ignored").unwrap();
        let map = compute_ephemeris_checksums(dir.path().to_str().unwrap());
        assert!(map.is_empty());
    }

    #[test]
    fn se1_file_produces_correct_sha256() {
        let dir = tempfile::tempdir().expect("tempdir");
        let content = b"test ephemeris data";
        std::fs::write(dir.path().join("test.se1"), content).unwrap();

        let map = compute_ephemeris_checksums(dir.path().to_str().unwrap());
        assert_eq!(map.len(), 1);

        let mut hasher = Sha256::new();
        hasher.update(content);
        let expected = format!("{:x}", hasher.finalize());
        assert_eq!(map["test.se1"], expected);
    }

    #[test]
    fn only_se1_files_are_included() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.se1"), b"data").unwrap();
        std::fs::write(dir.path().join("b.se1"), b"data2").unwrap();
        std::fs::write(dir.path().join("c.txt"), b"ignored").unwrap();

        let map = compute_ephemeris_checksums(dir.path().to_str().unwrap());
        assert_eq!(map.len(), 2);
        assert!(map.contains_key("a.se1"));
        assert!(map.contains_key("b.se1"));
        assert!(!map.contains_key("c.txt"));
    }
}

#[cfg(test)]
mod p4_contract_tests {
    use super::*;
    use noesis_core::CalculationMetadata;

    fn fixture(path: &str) -> Value {
        let raw = match path {
            "biofield" => include_str!("../tests/fixtures/p4/biofield-request.json"),
            "face" => include_str!("../tests/fixtures/p4/face-reading-request.json"),
            "raaga" => include_str!("../tests/fixtures/p4/raaga-request.json"),
            "sigil" => include_str!("../tests/fixtures/p4/sigil-forge-request.json"),
            "legacy" => include_str!("../tests/fixtures/p4/legacy-options-request.json"),
            "audio" => include_str!("../tests/fixtures/p4/generated-audio.json"),
            "image" => include_str!("../tests/fixtures/p4/generated-image.json"),
            _ => panic!("unknown fixture"),
        };
        serde_json::from_str(raw).expect("fixture must contain valid JSON")
    }

    #[test]
    fn frozen_sdk_requests_round_trip_exactly() {
        for name in ["biofield", "face", "raaga", "sigil"] {
            let expected = fixture(name);
            let input: ApiEngineInput =
                serde_json::from_value(expected.clone()).expect("SDK request should deserialize");
            assert_eq!(serde_json::to_value(input).unwrap(), expected);
        }
    }

    #[test]
    fn frozen_sdk_fields_normalize_into_canonical_options() {
        let input: ApiEngineInput =
            serde_json::from_value(fixture("raaga")).expect("SDK request should deserialize");
        let normalized = input.normalize();

        assert_eq!(normalized.options["melakarta"], serde_json::json!(29));
        assert_eq!(
            normalized.options["audio_ref"]["reference"],
            "file:local.m4a"
        );
        assert_eq!(
            normalized.options["consent"]["scopes"],
            serde_json::json!(["raaga-audio"])
        );
        assert!(validate_focus_engine_consent("raaga", &normalized).is_ok());
    }

    #[test]
    fn legacy_options_payload_remains_compatible() {
        let input: ApiEngineInput = serde_json::from_value(fixture("legacy")).unwrap();
        let normalized = input.normalize();

        assert_eq!(normalized.options["melakarta"], serde_json::json!(1));
        assert!(validate_focus_engine_consent("raaga", &normalized).is_ok());
    }

    #[test]
    fn legacy_biofield_media_options_remain_compatible() {
        let input: ApiEngineInput = serde_json::from_value(serde_json::json!({
            "options": {
                "image_data": {
                    "b64": "AAECf4D/",
                    "mime_type": "image/png"
                },
                "consent": {
                    "granted": true,
                    "scopes": ["biofield-capture"],
                    "timestamp": "2026-07-18T00:00:00Z"
                }
            }
        }))
        .unwrap();
        let normalized = input.normalize();

        assert_eq!(normalized.options["image_data"]["mime_type"], "image/png");
        assert!(validate_focus_engine_consent("biofield", &normalized).is_ok());
    }

    #[test]
    fn canonical_fields_override_duplicate_legacy_options() {
        let input: ApiEngineInput = serde_json::from_value(serde_json::json!({
            "consciousness_level": 3,
            "parameters": {"melakarta": 29},
            "audio_ref": {"reference": "file:canonical.m4a"},
            "options": {
                "consciousness_level": 1,
                "melakarta": 1,
                "audio_ref": {"reference": "file:legacy.m4a"}
            }
        }))
        .unwrap();
        let normalized = input.normalize();

        assert_eq!(normalized.options["consciousness_level"], 3);
        assert_eq!(normalized.options["melakarta"], 29);
        assert_eq!(
            normalized.options["audio_ref"]["reference"],
            "file:canonical.m4a"
        );
    }

    #[test]
    fn all_focus_engine_fixtures_satisfy_exact_consent_matrix() {
        for (engine_id, fixture_name) in [
            ("biofield", "biofield"),
            ("face-reading", "face"),
            ("raaga", "raaga"),
            ("sigil-forge", "sigil"),
        ] {
            let input: ApiEngineInput = serde_json::from_value(fixture(fixture_name)).unwrap();
            assert!(
                validate_focus_engine_consent(engine_id, &input.normalize()).is_ok(),
                "{engine_id} fixture must carry its exact SDK consent scope"
            );
        }
    }

    #[test]
    fn consent_scope_is_engine_specific_and_matches_sdk_error_code() {
        let input: ApiEngineInput = serde_json::from_value(serde_json::json!({
            "parameters": {},
            "image_data": {"b64": "AAEC"},
            "consent": {
                "granted": true,
                "scopes": ["biofield-capture"],
                "timestamp": "2026-07-18T00:00:00Z"
            }
        }))
        .unwrap();
        let error = validate_focus_engine_consent("face-reading", &input.normalize())
            .expect_err("wrong scope must fail closed");

        let (_, Json(response)) = error;
        assert_eq!(response.error_code, "CONSENT_REQUIRED");
    }

    #[test]
    fn multipart_image_encoding_preserves_every_byte() {
        let bytes = [0, 1, 2, 127, 128, 255, 0, 13, 10];
        let consent = serde_json::json!({
            "granted": true,
            "scopes": ["face-image"],
            "timestamp": "2026-07-18T00:00:00Z"
        });
        let media = upload_media_ref(&bytes, "image/png", Some(&consent));
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(media["b64"].as_str().unwrap())
            .unwrap();

        assert_eq!(decoded, bytes);
        assert_eq!(media["mime_type"], "image/png");
        assert_eq!(media["consent"], consent);
    }

    #[test]
    fn generated_media_aliases_match_frozen_fixtures_exactly() {
        let generated_audio = fixture("audio");
        let generated_image = fixture("image");
        let output = EngineOutput {
            engine_id: "raaga".to_string(),
            result: serde_json::json!({
                "generated_audio": generated_audio,
                "generated_image": generated_image,
            }),
            witness_prompt: "What do you hear?".to_string(),
            consciousness_level: 3,
            metadata: CalculationMetadata {
                calculation_time_ms: 1.5,
                backend: "typescript".to_string(),
                precision_achieved: "exact".to_string(),
                cached: false,
                timestamp: chrono::DateTime::parse_from_rfc3339("2026-07-18T00:00:00Z")
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                engine_version: "fixture".to_string(),
                fallback_used: false,
                provider_id: None,
            },
        };
        let response =
            serde_json::to_value(ApiEngineOutputResponse::from_engine_output(output, false))
                .unwrap();

        assert_eq!(response["generated_audio"], fixture("audio"));
        assert_eq!(response["generated_image"], fixture("image"));
        assert_eq!(response["result"]["generated_audio"], fixture("audio"));
        assert_eq!(response["result"]["generated_image"], fixture("image"));
        assert_eq!(response["processing_time_ms"], 1.5);
        assert_eq!(response["calculated_at"], "2026-07-18T00:00:00+00:00");
        assert_eq!(
            response["witness_prompts"][0]["prompt"],
            "What do you hear?"
        );
    }

    #[test]
    fn sigil_contract_provenance_is_lifted_into_envelope_and_stripped_from_result() {
        // Lane S4: a seven-field sigil provenance block stashed by the bridge
        // under the reserved key becomes the envelope's top-level `provenance`
        // and never appears inside `result`.
        let output = EngineOutput {
            engine_id: "sigil-forge".to_string(),
            result: serde_json::json!({
                "intention": "I see clearly",
                "generated_image": {"b64_json": "iVBORw0KGgo=", "metadata": {"provider": "nvidia"}},
                (noesis_bridge::CONTRACT_PROVENANCE_KEY): {
                    "runtime_kind": "typescript",
                    "implementation_version": "2.0.0",
                    "cached": false,
                    "fallback_used": false,
                    "backend_id": "nim-flux",
                    "provider_id": "nvidia",
                    "confidence": 0.9
                }
            }),
            witness_prompt: "What does the glyph hold?".to_string(),
            consciousness_level: 1,
            metadata: CalculationMetadata {
                calculation_time_ms: 1.5,
                backend: "typescript".to_string(),
                precision_achieved: "exact".to_string(),
                cached: false,
                timestamp: chrono::DateTime::parse_from_rfc3339("2026-10-26T00:00:00Z")
                    .unwrap()
                    .with_timezone(&chrono::Utc),
                engine_version: "fixture".to_string(),
                fallback_used: false,
                provider_id: None,
            },
        };
        let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
        let prov = envelope.provenance.as_ref().expect("lifted provenance");
        assert_eq!(
            prov.runtime_kind,
            noesis_core::contract::RuntimeKind::TypeScript
        );
        assert_eq!(prov.provider_id.as_deref(), Some("nvidia"));
        assert_eq!(prov.backend_id.as_deref(), Some("nim-flux"));
        assert_eq!(prov.confidence, Some(0.9));
        assert!(!prov.fallback_used);
        assert!(envelope
            .output
            .result
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
        let wire = serde_json::to_value(&envelope).unwrap();
        assert_eq!(wire["provenance"]["provider_id"], "nvidia");
        assert_eq!(wire["provenance"]["confidence"], 0.9);
        assert!(wire["result"]
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
        assert_eq!(wire["generated_image"]["b64_json"], "iVBORw0KGgo=");
    }
    #[test]
    fn sacred_geometry_api_envelope_matches_committed_fixture() {
        // GH #1401: build the real /calculate envelope from the sacred-geometry
        // sidecar fixture (bridge -> ApiEngineOutputResponse) and pin it as the
        // API-side fixture that the Rust SDK, TUI renderer and TS SDK probes
        // consume. Set UPDATE_SACRED_GEOMETRY_FIXTURE=1 to rewrite it.
        const ENVELOPE_PATH: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../ts-engines/tests/fixtures/sacred-geometry/api-envelope-seed-1401.json"
        );
        let sidecar: Value = serde_json::from_str(include_str!(
            "../../../ts-engines/tests/fixtures/sacred-geometry/bridge-round-trip-seed-1401.json"
        ))
        .unwrap();
        let response: noesis_bridge::ts_client::TsEngineResponse =
            serde_json::from_value(sidecar["sidecar_response"].clone()).unwrap();
        let mut output = noesis_bridge::ts_response_into_output(response, 0);
        // The bridge stamps its own crate version; pin it so releases don't churn the fixture.
        output.metadata.engine_version = "fixture".to_string();

        let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
        let wire = serde_json::to_value(&envelope).unwrap();

        if std::env::var_os("UPDATE_SACRED_GEOMETRY_FIXTURE").is_some() {
            let mut text = serde_json::to_string_pretty(&wire).unwrap();
            text.push('\n');
            std::fs::write(ENVELOPE_PATH, text).unwrap();
        }
        let committed: Value =
            serde_json::from_str(&std::fs::read_to_string(ENVELOPE_PATH).unwrap()).unwrap();
        assert_eq!(
            wire, committed,
            "api envelope drifted from the committed fixture"
        );

        // The bridge block is lifted to the top level and stripped from result;
        // the engine's own per-part provenance stays inside result.
        assert_eq!(wire["provenance"]["fallback_used"], false);
        assert_eq!(wire["provenance"]["runtime_kind"], "typescript");
        assert!(wire["result"]
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
        assert_eq!(
            wire["result"]["provenance_detail"],
            sidecar["sidecar_response"]["result"]["provenance_detail"]
        );
        assert_eq!(
            wire["result"]["provenance_detail"]["calculated_geometry"]["status"],
            "calculated"
        );

        // GH #1411: the envelope carries every witness prompt with its context
        // and themes, matching what the engine emitted; nothing leaks into result.
        assert_eq!(
            wire["witness_prompts"],
            sidecar["sidecar_response"]["witness_prompts"]
        );
        assert_eq!(wire["witness_prompts"].as_array().unwrap().len(), 3);
        assert_eq!(wire["witness_prompt"], wire["witness_prompts"][0]["prompt"]);
        assert!(wire["result"]
            .get(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY)
            .is_none());

        // The stored reading keeps the same block beside `result`, and neither
        // reserved scaffolding key.
        let persisted = envelope.reading_result_data();
        assert_eq!(persisted["provenance"], wire["provenance"]);
        assert_eq!(persisted["result"], wire["result"]);
        let stored = persisted.to_string();
        assert!(!stored.contains(noesis_bridge::CONTRACT_PROVENANCE_KEY));
        assert!(!stored.contains(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY));
    }

    #[test]
    fn enneagram_api_envelope_lifts_provenance_for_both_paths() {
        // GH #1311: real enneagram sidecar responses (assessment and direct
        // lookup) go through the bridge and into the /calculate envelope. The
        // envelope must carry each block verbatim at the top level, strip it
        // from result, keep typeSource, and never give a lookup a confidence.
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../ts-engines/tests/fixtures/enneagram/bridge-round-trip.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 2);

        let mut backends = Vec::new();
        for case in cases {
            let sidecar = &case["sidecar_response"];
            let response: noesis_bridge::ts_client::TsEngineResponse =
                serde_json::from_value(sidecar.clone()).unwrap();
            let output = noesis_bridge::ts_response_into_output(response, 1);
            let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
            let wire = serde_json::to_value(&envelope).unwrap();

            assert_eq!(
                wire["provenance"], sidecar["provenance"],
                "{}",
                case["name"]
            );
            assert!(wire["result"]
                .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
                .is_none());
            assert_eq!(
                wire["result"]["typeSource"],
                sidecar["result"]["typeSource"]
            );
            assert_eq!(wire["provenance"]["fallback_used"], false);
            assert!(wire["provenance"].get("provider_id").is_none());
            backends.push(wire["provenance"]["backend_id"].clone());

            match sidecar["result"]["typeSource"].as_str().unwrap() {
                "assessment" => {
                    assert_eq!(wire["provenance"]["confidence"], 0.78);
                    assert_eq!(wire["result"]["assessment"]["answeredCount"], 35);
                }
                "user-supplied" => {
                    assert!(
                        wire["provenance"].get("confidence").is_none(),
                        "a direct lookup must not carry a confidence"
                    );
                    assert_eq!(wire["result"]["suppliedWing"], 5);
                    assert!(wire["result"].get("assessment").is_none());
                }
                other => panic!("unexpected typeSource {other}"),
            }
        }
        assert_eq!(
            backends,
            vec![
                serde_json::json!("enneagram-assessment"),
                serde_json::json!("enneagram-type-lookup")
            ]
        );
    }

    /// The seed-42 i-ching sidecar fixture as the bridge hands it to the API.
    fn i_ching_fixture_output() -> (Value, EngineOutput) {
        let sidecar: Value = serde_json::from_str(include_str!(
            "../../../ts-engines/tests/fixtures/i-ching/bridge-round-trip-seed-42.json"
        ))
        .unwrap();
        let response: noesis_bridge::ts_client::TsEngineResponse =
            serde_json::from_value(sidecar["sidecar_response"].clone()).unwrap();
        let mut output = noesis_bridge::ts_response_into_output(response, 0);
        // The bridge stamps its own crate version; pin it so releases don't churn the fixture.
        output.metadata.engine_version = "fixture".to_string();
        (sidecar["sidecar_response"].clone(), output)
    }

    /// Compare `wire` with a committed fixture, rewriting it when `update_var` is set.
    fn assert_matches_fixture(wire: &Value, path: &str, update_var: &str) {
        if std::env::var_os(update_var).is_some() {
            let mut text = serde_json::to_string_pretty(wire).unwrap();
            text.push('\n');
            std::fs::write(path, text).unwrap();
        }
        let committed: Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(
            wire, &committed,
            "{path} drifted from the committed fixture"
        );
    }

    #[test]
    fn i_ching_api_envelope_and_persisted_reading_keep_derivation() {
        // #1341: pin the /calculate envelope the Rust SDK, TUI and TS SDK probes
        // consume. Set UPDATE_I_CHING_FIXTURE=1 to rewrite it.
        let (sidecar, output) = i_ching_fixture_output();
        let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
        let wire = serde_json::to_value(&envelope).unwrap();
        assert_matches_fixture(
            &wire,
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../ts-engines/tests/fixtures/i-ching/api-envelope-seed-42.json"
            ),
            "UPDATE_I_CHING_FIXTURE",
        );
        // Same JSON number either way: the sidecar sends `1`, the typed f64 `1.0`.
        let parse = |v: &Value| -> noesis_core::contract::Provenance {
            serde_json::from_value(v.clone()).unwrap()
        };
        assert_eq!(parse(&wire["provenance"]), parse(&sidecar["provenance"]));
        assert_eq!(wire["result"], sidecar["result"]);

        // calculate_handler persists `envelope.reading_result_data()`: cast/derived
        // origins survive, and so does the whole contract block, beside `result`.
        let persisted = envelope.reading_result_data();
        assert_eq!(persisted["result"], sidecar["result"]);
        assert_eq!(
            persisted["result"]["derivation"]["line_values"]["origin"],
            "cast"
        );
        assert_eq!(persisted["provenance"], wire["provenance"]);
        assert_eq!(persisted["provenance"]["confidence"], 1.0);
        assert!(persisted["result"]
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
        // GH #1411: the witness scaffolding key is never stored either.
        assert!(!persisted
            .to_string()
            .contains(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY));
    }

    #[test]
    fn i_ching_workflow_response_and_persisted_reading_keep_derivation() {
        // #1341: decision-support runs i-ching. Pin the workflow response the SDK
        // probes consume. Set UPDATE_I_CHING_FIXTURE=1 to rewrite it.
        let (sidecar, output) = i_ching_fixture_output();
        let mut workflow = WorkflowResult {
            workflow_id: "decision-support".to_string(),
            engine_outputs: HashMap::from([("i-ching".to_string(), output)]),
            synthesis: None,
            total_time_ms: 0.0,
            timestamp: "2026-11-07T00:00:00Z".parse().unwrap(),
        };
        let provenance = strip_workflow_contract_provenance(&mut workflow, |_| false);
        let parse = |v: &Value| -> noesis_core::contract::Provenance {
            serde_json::from_value(v.clone()).unwrap()
        };

        // workflow_handler persists `workflow_reading_result_data` after the
        // strip: derivation stays, and the engine's contract block sits beside
        // its `result`.
        let persisted = workflow_reading_result_data(&workflow, &provenance);
        assert_eq!(
            persisted["engine_outputs"]["i-ching"]["result"],
            sidecar["result"]
        );
        assert_eq!(
            parse(&persisted["engine_outputs"]["i-ching"]["provenance"]),
            parse(&sidecar["provenance"])
        );
        assert!(persisted["engine_outputs"]["i-ching"]["result"]
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
        // GH #1411: the witness scaffolding key is never stored either.
        assert!(!persisted
            .to_string()
            .contains(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY));

        let wire =
            serde_json::to_value(ApiWorkflowResultResponse::new(workflow, provenance)).unwrap();
        assert_matches_fixture(
            &wire,
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../ts-engines/tests/fixtures/i-ching/api-workflow-seed-42.json"
            ),
            "UPDATE_I_CHING_FIXTURE",
        );
        let engine_result = &wire["engine_results"]["i-ching"];
        assert_eq!(
            parse(&engine_result["provenance"]),
            parse(&sidecar["provenance"])
        );
        assert_eq!(engine_result["result"], sidecar["result"]);
        assert!(wire["engine_outputs"]["i-ching"]
            .get("provenance")
            .is_none());
    }

    #[tokio::test]
    #[ignore = "requires Postgres: scripts/cloud/test-db.sh, then DATABASE_URL"]
    async fn i_ching_readings_round_trip_keeps_derivation() {
        // #1341: store i-ching readings in `readings` exactly as calculate_handler
        // and workflow_handler build them, then read them back.
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres@localhost/noesis_test".to_string());
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(2)
            .connect(&database_url)
            .await
            .expect("connect to test database");
        let user = UserRepository::new(pool.clone())
            .create_user(
                &format!("i-ching-{}@example.com", uuid::Uuid::new_v4()),
                "test_password_hash",
                "I Ching Readings Test User",
            )
            .await
            .expect("create test user");
        let readings = ReadingsRepository::new(pool);
        let reading =
            |engine_id: &str, workflow_id: Option<String>, result_data: Value| NewReading {
                user_id: user.id,
                engine_id: engine_id.to_string(),
                workflow_id,
                input_hash: "synthetic-seed-42".to_string(),
                input_data: serde_json::json!({"seed": 42}),
                result_data,
                witness_prompt: None,
                consciousness_level: 0,
                calculation_time_ms: Some(0.0),
                client_event_id: None,
                client_device_id: None,
                device_platform: None,
                device_app_version: None,
            };

        let (sidecar, output) = i_ching_fixture_output();
        let envelope = ApiEngineOutputResponse::from_engine_output(output.clone(), false);
        let single = readings
            .save_reading(&reading("i-ching", None, envelope.reading_result_data()))
            .await
            .expect("save calculate reading");

        let mut workflow = WorkflowResult {
            workflow_id: "decision-support".to_string(),
            engine_outputs: HashMap::from([("i-ching".to_string(), output)]),
            synthesis: None,
            total_time_ms: 0.0,
            timestamp: "2026-11-07T00:00:00Z".parse().unwrap(),
        };
        let provenance = strip_workflow_contract_provenance(&mut workflow, |_| false);
        let flow = readings
            .save_reading(&reading(
                "workflow:decision-support",
                Some("decision-support".to_string()),
                workflow_reading_result_data(&workflow, &provenance),
            ))
            .await
            .expect("save workflow reading");

        let sidecar_block: noesis_core::contract::Provenance =
            serde_json::from_value(sidecar["provenance"].clone()).unwrap();
        for (id, path, block_path) in [
            (single, "/result", "/provenance"),
            (
                flow,
                "/engine_outputs/i-ching/result",
                "/engine_outputs/i-ching/provenance",
            ),
        ] {
            let stored = readings
                .get_reading(id, user.id)
                .await
                .expect("load reading")
                .expect("reading exists");
            let result = stored.result_data.pointer(path).expect("stored result");
            assert_eq!(result, &sidecar["result"], "{path}");
            assert_eq!(result["derivation"]["line_values"]["origin"], "cast");
            assert!(result.get(noesis_bridge::CONTRACT_PROVENANCE_KEY).is_none());
            assert!(!stored
                .result_data
                .to_string()
                .contains(noesis_bridge::CONTRACT_WITNESS_PROMPTS_KEY));
            // The contract block is stored beside `result` and reloads intact.
            let block: noesis_core::contract::Provenance = serde_json::from_value(
                stored
                    .result_data
                    .pointer(block_path)
                    .expect("stored block")
                    .clone(),
            )
            .unwrap();
            assert_eq!(block, sidecar_block, "{block_path}");
            assert_eq!(block.confidence, Some(1.0));
        }
    }

    #[test]
    fn invalid_contract_provenance_is_dropped_not_leaked() {
        let output = EngineOutput {
            engine_id: "sigil-forge".to_string(),
            result: serde_json::json!({
                (noesis_bridge::CONTRACT_PROVENANCE_KEY): {"runtime_kind": "bogus", "extra": 1}
            }),
            witness_prompt: String::new(),
            consciousness_level: 1,
            metadata: CalculationMetadata {
                calculation_time_ms: 0.0,
                backend: "typescript".to_string(),
                precision_achieved: "exact".to_string(),
                cached: false,
                timestamp: chrono::Utc::now(),
                engine_version: "fixture".to_string(),
                fallback_used: false,
                provider_id: None,
            },
        };
        let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
        assert!(envelope.provenance.is_none());
        assert!(envelope
            .output
            .result
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
    }

    fn native_output(fallback_used: bool, provider_id: Option<&str>) -> EngineOutput {
        EngineOutput {
            engine_id: "panchanga".to_string(),
            result: serde_json::json!({"tithi_name": "Pratipada"}),
            witness_prompt: "What do you notice?".to_string(),
            consciousness_level: 0,
            metadata: CalculationMetadata {
                calculation_time_ms: 0.5,
                backend: "native-rust".to_string(),
                precision_achieved: "Standard".to_string(),
                cached: false,
                timestamp: chrono::Utc::now(),
                engine_version: "0.1.0".to_string(),
                fallback_used,
                provider_id: provider_id.map(str::to_string),
            },
        }
    }

    #[test]
    fn native_engine_envelope_derives_block_from_metadata() {
        let envelope =
            ApiEngineOutputResponse::from_engine_output(native_output(false, None), true);
        let prov = envelope.provenance.as_ref().expect("native block derived");
        assert_eq!(
            prov.runtime_kind,
            noesis_core::contract::RuntimeKind::Native
        );
        assert_eq!(prov.implementation_version, "0.1.0");
        assert!(!prov.cached);
        assert!(!prov.fallback_used);
        assert_eq!(prov.backend_id.as_deref(), Some("native-rust"));
        assert!(prov.provider_id.is_none());
        assert!(prov.confidence.is_none());
    }

    #[test]
    fn native_fallback_and_provider_reach_the_wire_and_round_trip() {
        let envelope = ApiEngineOutputResponse::from_engine_output(
            native_output(true, Some("vedic-api")),
            true,
        );
        let wire = serde_json::to_value(&envelope).unwrap();
        let block = &wire["provenance"];
        let keys: std::collections::BTreeSet<&str> = block
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            std::collections::BTreeSet::from([
                "runtime_kind",
                "implementation_version",
                "cached",
                "fallback_used",
                "backend_id",
                "provider_id",
            ])
        );
        assert_eq!(block["runtime_kind"], "native");
        assert_eq!(block["fallback_used"], true);
        let parsed: noesis_core::contract::Provenance =
            serde_json::from_value(block.clone()).expect("deny_unknown_fields parse");
        assert_eq!(&serde_json::to_value(&parsed).unwrap(), block);
        assert!(wire["result"]
            .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
            .is_none());
    }

    #[test]
    fn bridge_engine_without_sidecar_block_gets_no_derived_block() {
        let mut output = native_output(false, None);
        output.engine_id = "tarot".to_string();
        output.metadata.backend = "typescript".to_string();
        let envelope = ApiEngineOutputResponse::from_engine_output(output, false);
        assert!(envelope.provenance.is_none());
    }

    #[test]
    fn workflow_strip_lifts_bridge_blocks_and_derives_native_ones() {
        let mut bridge = native_output(false, None);
        bridge.engine_id = "sigil-forge".to_string();
        bridge.result = serde_json::json!({
            (noesis_bridge::CONTRACT_PROVENANCE_KEY): {
                "runtime_kind": "typescript",
                "implementation_version": "2.0.0",
                "cached": false,
                "fallback_used": true
            }
        });
        let mut malformed = native_output(false, None);
        malformed.engine_id = "tarot".to_string();
        malformed.result = serde_json::json!({
            (noesis_bridge::CONTRACT_PROVENANCE_KEY): {"runtime_kind": "bogus"}
        });
        let mut workflow = WorkflowResult {
            workflow_id: "test".to_string(),
            engine_outputs: HashMap::from([
                ("panchanga".to_string(), native_output(true, None)),
                ("sigil-forge".to_string(), bridge),
                ("tarot".to_string(), malformed),
            ]),
            synthesis: None,
            total_time_ms: 1.0,
            timestamp: chrono::Utc::now(),
        };

        let provenance = strip_workflow_contract_provenance(&mut workflow, |id| id == "panchanga");

        assert_eq!(
            provenance["panchanga"].runtime_kind,
            noesis_core::contract::RuntimeKind::Native
        );
        assert!(provenance["panchanga"].fallback_used);
        assert_eq!(
            provenance["sigil-forge"].runtime_kind,
            noesis_core::contract::RuntimeKind::TypeScript
        );
        assert!(!provenance.contains_key("tarot"));
        for output in workflow.engine_outputs.values() {
            assert!(output
                .result
                .get(noesis_bridge::CONTRACT_PROVENANCE_KEY)
                .is_none());
        }

        let response =
            serde_json::to_value(ApiWorkflowResultResponse::new(workflow, provenance)).unwrap();
        assert_eq!(
            response["engine_results"]["panchanga"]["provenance"]["runtime_kind"],
            "native"
        );
        assert!(response["engine_results"]["tarot"]
            .get("provenance")
            .is_none());
        assert!(response["engine_outputs"]["panchanga"]
            .get("provenance")
            .is_none());
    }

    fn scope_user(permissions: &[&str]) -> AuthUser {
        AuthUser {
            user_id: "user-1".to_string(),
            tier: "premium".to_string(),
            permissions: permissions.iter().map(|p| p.to_string()).collect(),
            rate_limit: 60,
            consciousness_level: 2,
            jti: None,
            token_exp: None,
        }
    }

    #[test]
    fn engine_scope_mode_parses_env_values_and_defaults_to_audit() {
        assert_eq!(EngineScopeMode::parse(None), EngineScopeMode::Audit);
        assert_eq!(EngineScopeMode::parse(Some("")), EngineScopeMode::Audit);
        assert_eq!(
            EngineScopeMode::parse(Some("audit")),
            EngineScopeMode::Audit
        );
        assert_eq!(EngineScopeMode::parse(Some("off")), EngineScopeMode::Off);
        assert_eq!(
            EngineScopeMode::parse(Some(" Enforce ")),
            EngineScopeMode::Enforce
        );
        assert_eq!(
            EngineScopeMode::parse(Some("bogus")),
            EngineScopeMode::Audit
        );
    }

    #[test]
    fn api_key_without_engine_scope_is_denied_in_enforce_mode() {
        // Exactly the production finding: a key with only face-reading:read
        // must not execute panchanga.
        let user = scope_user(&["basic:access", "face-reading:read"]);
        assert_eq!(
            check_engine_scope(&user, "panchanga", true),
            Err("panchanga:read".to_string())
        );
        let err = enforce_engine_scope_with_mode(
            &user,
            true,
            "panchanga",
            "engines/calculate",
            EngineScopeMode::Enforce,
        )
        .expect_err("enforce mode must reject");
        assert_eq!(err.0, StatusCode::FORBIDDEN);
        assert_eq!(err.1 .0.error_code, "ENGINE_SCOPE_FORBIDDEN");
        assert_eq!(
            err.1 .0.details.as_ref().unwrap()["required_permission"],
            serde_json::json!("panchanga:read")
        );
    }

    #[test]
    fn api_key_with_engine_scope_or_wildcard_is_allowed() {
        let scoped = scope_user(&["basic:access", "face-reading:read"]);
        assert_eq!(check_engine_scope(&scoped, "face-reading", true), Ok(()));
        for wildcard in ["engines:*", "admin:*", "*"] {
            let user = scope_user(&["basic:access", wildcard]);
            assert_eq!(
                check_engine_scope(&user, "panchanga", true),
                Ok(()),
                "{wildcard}"
            );
        }
    }

    #[test]
    fn non_api_key_principals_are_not_scope_checked() {
        // JWT and Cloudflare Access users carry only basic:access by design and
        // may have no jti at all (cf_access::auth_user_from_parts); their engine
        // access is tier-governed, so only the explicit API-key marker triggers
        // the scope rule.
        let user = scope_user(&["basic:access"]);
        assert_eq!(check_engine_scope(&user, "panchanga", false), Ok(()));
        assert!(enforce_engine_scope_with_mode(
            &user,
            false,
            "panchanga",
            "engines/calculate",
            EngineScopeMode::Enforce
        )
        .is_ok());
        // The same principal *as an API key* is denied.
        assert!(enforce_engine_scope_with_mode(
            &user,
            true,
            "panchanga",
            "engines/calculate",
            EngineScopeMode::Enforce
        )
        .is_err());
    }

    #[test]
    fn audit_and_off_modes_never_block() {
        let user = scope_user(&["basic:access"]);
        for mode in [EngineScopeMode::Audit, EngineScopeMode::Off] {
            assert!(
                enforce_engine_scope_with_mode(&user, true, "panchanga", "engines/calculate", mode)
                    .is_ok(),
                "{mode:?}"
            );
        }
    }

    #[tokio::test]
    async fn sidecar_probe_honours_capability_status() {
        use wiremock::{
            matchers::{method, path},
            Mock, MockServer, ResponseTemplate,
        };

        async fn probe_with(body: serde_json::Value) -> DependencyHealthEntry {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/health"))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&server)
                .await;
            probe_dependency_sidecar(
                "mediapipe-face-mesh",
                server.uri(),
                Duration::from_millis(1_000),
                false,
            )
            .await
        }

        // A 200 whose body says the capability is degraded must not read as ready:
        // this is exactly the mediapipe-1.x case where the module imports but the
        // face-mesh graph never initialises.
        let degraded = probe_with(serde_json::json!({
            "status": "healthy",
            "capability_status": "degraded",
            "facemesh_ready": false
        }))
        .await;
        assert_eq!(degraded.status, "degraded");

        let unavailable = probe_with(
            serde_json::json!({"status": "healthy", "capability_status": "unavailable"}),
        )
        .await;
        assert_eq!(unavailable.status, "unavailable");

        let available =
            probe_with(serde_json::json!({"status": "healthy", "capability_status": "available"}))
                .await;
        assert_eq!(available.status, "ready");

        // Legacy sidecars without the field keep the old 200 == ready behaviour.
        let legacy = probe_with(serde_json::json!({"status": "healthy"})).await;
        assert_eq!(legacy.status, "ready");
    }

    #[test]
    fn dependency_response_has_strict_allowlisted_shape_and_no_leaks() {
        let response = DependencyHealthResponse {
            status: "unavailable".to_string(),
            engines: vec![DependencyHealthEntry {
                id: "raaga".to_string(),
                status: "unavailable".to_string(),
                reason: "TypeScript runtime unavailable".to_string(),
            }],
            sidecars: vec![DependencyHealthEntry {
                id: "mediapipe-face-mesh".to_string(),
                status: "unavailable".to_string(),
                reason: "health check failed".to_string(),
            }],
            providers: vec![DependencyHealthEntry {
                id: "nvidia".to_string(),
                status: "ready".to_string(),
                reason: "configured".to_string(),
            }],
        };
        let value = serde_json::to_value(response).unwrap();
        let top_keys = value
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        let entry_keys = value["engines"][0]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        let body = value.to_string();

        assert_eq!(top_keys, ["engines", "providers", "sidecars", "status"]);
        assert_eq!(entry_keys, ["id", "reason", "status"]);
        for forbidden in [
            "token", "api_key", "http://", "https://", "version", "stack", "trace",
        ] {
            assert!(!body.to_ascii_lowercase().contains(forbidden));
        }
    }

    #[test]
    fn dependency_providers_include_only_nonempty_configuration() {
        let providers = configured_provider_ids([
            ("nvidia", Some("configured-secret".to_string())),
            ("nano-banana", Some("   ".to_string())),
            ("kimi", None),
        ]);

        assert_eq!(providers, ["nvidia"]);
        assert!(!format!("{providers:?}").contains("configured-secret"));
    }

    #[test]
    fn legacy_liveness_schema_is_unchanged() {
        let value = serde_json::to_value(HealthResponse {
            status: "ok".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            uptime_seconds: 0,
            engines_loaded: 21,
            workflows_loaded: 6,
        })
        .unwrap();
        let keys = value
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();

        assert_eq!(
            keys,
            [
                "engines_loaded",
                "status",
                "uptime_seconds",
                "version",
                "workflows_loaded"
            ]
        );
        assert_eq!(value["status"], "ok");
    }
}

#[cfg(test)]
mod vedic_chart_math_tests {
    use super::*;

    #[test]
    fn navamsa_all_signs_and_subdivisions_match_traditional_mapping() {
        // Independent zero-based sign table: fire starts Aries, earth Capricorn,
        // air Libra, and water Cancer, then each subdivision advances one sign.
        let expected = [
            [0, 1, 2, 3, 4, 5, 6, 7, 8],
            [9, 10, 11, 0, 1, 2, 3, 4, 5],
            [6, 7, 8, 9, 10, 11, 0, 1, 2],
            [3, 4, 5, 6, 7, 8, 9, 10, 11],
            [0, 1, 2, 3, 4, 5, 6, 7, 8],
            [9, 10, 11, 0, 1, 2, 3, 4, 5],
            [6, 7, 8, 9, 10, 11, 0, 1, 2],
            [3, 4, 5, 6, 7, 8, 9, 10, 11],
            [0, 1, 2, 3, 4, 5, 6, 7, 8],
            [9, 10, 11, 0, 1, 2, 3, 4, 5],
            [6, 7, 8, 9, 10, 11, 0, 1, 2],
            [3, 4, 5, 6, 7, 8, 9, 10, 11],
        ];

        for (sign, subdivisions) in expected.iter().enumerate() {
            for (subdivision, &expected_sign) in subdivisions.iter().enumerate() {
                let degree = (subdivision as f64 + 0.5) * (30.0 / 9.0);
                assert_eq!(
                    navamsa_sign_idx(sign, degree),
                    expected_sign,
                    "D1 sign {sign}, subdivision {subdivision}"
                );
            }
        }
    }

    #[test]
    fn navamsa_preserves_opposition_in_every_subdivision() {
        for sign in 0..12 {
            for subdivision in 0..9 {
                let degree = (subdivision as f64 + 0.5) * (30.0 / 9.0);
                let first = navamsa_sign_idx(sign, degree);
                let opposite = navamsa_sign_idx((sign + 6) % 12, degree);
                assert_eq!(
                    opposite,
                    (first + 6) % 12,
                    "D1 sign {sign}, subdivision {subdivision}"
                );
            }
        }
    }

    #[test]
    fn d9_chart_preserves_nodes_and_vargottama_records() {
        let birth = ResolvedBirthDetails {
            year: 2000,
            month: 1,
            day: 1,
            hour: 12,
            minute: 0,
            second: 0,
            latitude: 0.0,
            longitude: 0.0,
            timezone_offset_hours: 0.0,
        };
        let d1 = serde_json::json!({
            "native": {"fixture": "synthetic-chart"},
            "ascendant": {"sign": "cancer", "degree": 0.0},
            "planets": [
                {"name": "Sun", "sign": "cancer", "degree": 1.0},
                {"name": "Moon", "sign": "taurus", "degree": 1.0},
                {"name": "Rahu", "sign": "capricorn", "degree": 23.0},
                {"name": "Ketu", "sign": "cancer", "degree": 23.0}
            ]
        });

        let d9 = build_d9_chart(&birth, &d1);
        let positions = d9["navamsa_positions"].as_array().unwrap();
        assert_eq!(d9["d9_lagna"], "cancer");
        assert_eq!(d9["source"], d1["native"]);
        assert_eq!(positions[0]["sign"], "cancer");
        assert_eq!(positions[0]["degree"], 9.0);
        assert_eq!(positions[0]["is_vargottama"], true);
        assert_eq!(positions[1]["sign"], "capricorn");
        assert_eq!(positions[1]["is_vargottama"], false);
        assert_eq!(positions[2]["sign"], "cancer");
        assert_eq!(positions[3]["sign"], "capricorn");
        let rahu_degree = positions[2]["degree"].as_f64().unwrap();
        let ketu_degree = positions[3]["degree"].as_f64().unwrap();
        assert!((rahu_degree - 27.0).abs() < 1e-12);
        assert_eq!(rahu_degree, ketu_degree);
        assert_eq!(d9["vargottama"], serde_json::json!(["Sun"]));
    }
}
