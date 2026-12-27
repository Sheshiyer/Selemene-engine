use crate::birth_chart::types::{Planet, ZodiacSign};
use crate::vargas::dasamsa::calculate_dasamsa_sign;

use super::*;

fn synthetic_subject_a_chart() -> LineageChart {
    // Scorpio Lagna 12.11° (222.11°), synthetic derived sidereal longitudes matching the
    // canonical noesis.vedic-lineage.v1 verification anchors (zero birth data).
    LineageChart::new(
        222.11,
        GrahaPositions {
            sun: 116.35,     // Cancer 26.35° (near-boundary Gandanta)
            moon: 164.50,    // Virgo 14.50°
            mars: 131.20,    // Leo 11.20° -> AL(Scorpio) raw Taurus (7th) -> Aquarius H4
            mercury: 138.40, // Leo 18.40°
            jupiter: 119.76, // Cancer 29.76° (Gandanta WaterEnd, AK, D10 Sagittarius, AT Mercury)
            venus: 142.10,   // Leo 22.10° -> A7(Taurus) -> Leo H10; UL(Libra) -> Gemini H8
            saturn: 277.05,  // Capricorn 7.05° (7-graha DK, A4(Aquarius) -> Sagittarius H2)
            rahu: 264.82,    // Sagittarius 24.82° (8-graha reversed age 5.18° -> 8-graha DK)
            ketu: 84.82,     // Gemini 24.82° (H8 from Scorpio)
        },
    )
    .expect("valid synthetic subject_a chart")
}

fn synthetic_subject_b_chart() -> LineageChart {
    // Pisces Lagna 21.18° (351.18°), synthetic derived sidereal longitudes matching the
    // canonical noesis.vedic-lineage.v1 verification anchors (zero birth data).
    LineageChart::new(
        351.18,
        GrahaPositions {
            sun: 177.80,     // Virgo 27.80° (AK, dispositor Mercury opposite Rahu)
            moon: 113.40,    // Cancer 23.40°
            mars: 162.10,    // Virgo 12.10°
            mercury: 195.25, // Libra 15.25° -> A4(Gemini)->Aquarius H12, A7(Virgo)->Scorpio H9
            jupiter: 1.41,   // Aries 1.41° (Gandanta FireStart, shallow DK, AL->Taurus H3, D10 Aries, AT Mercury)
            venus: 199.60,   // Libra 19.60°
            saturn: 218.75,  // Scorpio 8.75° -> UL(Aquarius) raw Leo (7th) -> Taurus H3
            rahu: 354.10,    // Pisces 24.10° (reversed age 5.90° > 1.41°, Jupiter stays 8-graha DK)
            ketu: 174.10,    // Virgo 24.10°
        },
    )
    .expect("valid synthetic subject_b chart")
}

#[test]
fn test_subject_a_anchor_parity() {
    let chart = synthetic_subject_a_chart();
    assert_eq!(chart.lagna_sign(), ZodiacSign::Scorpio);

    // 7-graha default: AK = Jupiter, DK = Saturn
    assert_eq!(KarakaScheme::default(), KarakaScheme::SevenGraha);
    let k7 = calculate_karakas(&chart.positions, KarakaScheme::default(), ChartGender::Male)
        .expect("7-graha karakas");
    assert_eq!(k7.status, KarakaStatus::Available);
    assert_eq!(k7.role(KarakaRole::Ak).unwrap().body, Planet::Jupiter);
    assert_eq!(k7.role(KarakaRole::Dk).unwrap().body, Planet::Saturn);
    assert!(k7.gender_caveat.is_none());
    assert!(!k7.citations.is_empty());

    // 8-graha Visti: AK = Jupiter, DK = Rahu (age 5.18°)
    let k8 = karakas_eight_graha_visti(&chart.positions, ChartGender::Male)
        .expect("8-graha karakas");
    assert_eq!(k8.status, KarakaStatus::Available);
    assert_eq!(k8.role(KarakaRole::Ak).unwrap().body, Planet::Jupiter);
    let dk8 = k8.role(KarakaRole::Dk).unwrap();
    assert_eq!(dk8.body, Planet::Rahu);
    assert!(dk8.reversed);
    assert!((dk8.age - 5.18).abs() < 1e-9);
    assert!(!k8.shallow_dk.as_ref().unwrap().flagged);
    assert!(!k8.citations.is_empty());

    // Gandanta: Jupiter Cancer 29.76° flagged, Sun Cancer 26.35° near-boundary
    let gand = calculate_gandanta(&chart.positions, Some(chart.lagna)).expect("gandanta");
    assert_eq!(gand.flagged.len(), 1);
    assert_eq!(gand.flagged[0].body, Planet::Jupiter);
    assert_eq!(gand.flagged[0].sign, ZodiacSign::Cancer);
    assert_eq!(gand.flagged[0].edge, Some(GandantaEdge::WaterEnd));
    assert_eq!(
        gand.flagged[0].diagnostic_flag.as_deref(),
        Some("truth-testing-knot")
    );
    assert_eq!(gand.near_boundary.len(), 1);
    assert_eq!(gand.near_boundary[0].body, Planet::Sun);
    assert_eq!(gand.near_boundary[0].sign, ZodiacSign::Cancer);
    assert_eq!(
        gand.shreem_reference.kind,
        "practice-guidance-not-calculation"
    );
    assert!(!gand.citations.is_empty());

    // Arudhas: AL Aq H4, A4 Sg H2, A7 Le H10, UL Ge H8
    let arudhas = arudhas_parashara_jaimini(&chart).expect("arudhas");
    assert_eq!(arudhas.al.jaimini.sign, ZodiacSign::Aquarius);
    assert_eq!(arudhas.al.jaimini.house, 4);
    assert_eq!(arudhas.al.jaimini.exception, Some(ArudhaException::SeventhToFourth));
    let al_dual = arudhas
        .al
        .dual_lordship_note
        .as_ref()
        .expect("Scorpio AL carries dual lordship note");
    assert_eq!(al_dual.co_lords, [Planet::Mars, Planet::Ketu]);
    assert!(!al_dual.dual_lordship_applied);
    assert_eq!(al_dual.status, "open-pending-own-sign-and-tiebreaker-pin");

    assert_eq!(arudhas.a4.jaimini.sign, ZodiacSign::Sagittarius);
    assert_eq!(arudhas.a4.jaimini.house, 2);
    let a4_dual = arudhas
        .a4
        .dual_lordship_note
        .as_ref()
        .expect("Aquarius A4 carries dual lordship note");
    assert_eq!(a4_dual.co_lords, [Planet::Saturn, Planet::Rahu]);
    assert!(!a4_dual.dual_lordship_applied);

    assert_eq!(arudhas.a7.jaimini.sign, ZodiacSign::Leo);
    assert_eq!(arudhas.a7.jaimini.house, 10);
    assert!(arudhas.a7.dual_lordship_note.is_none());

    assert_eq!(arudhas.ul.jaimini.sign, ZodiacSign::Gemini);
    assert_eq!(arudhas.ul.jaimini.house, 8);
    assert!(arudhas.ul.dual_lordship_note.is_none());
    assert!(!arudhas.citations.is_empty());

    // Confirm Parashara precedes Jaimini in serialized JSON
    let al_json = serde_json::to_string(&arudhas.al).expect("serialize AL");
    let p_pos = al_json.find("\"parashara\"").expect("parashara field");
    let j_pos = al_json.find("\"jaimini\"").expect("jaimini field");
    assert!(p_pos < j_pos, "parashara must serialize before jaimini");

    // Specialization & D10 Jupiter = Sagittarius (OpenUnconfirmed)
    // Per BPHS 46.157, Pisces is ruled solely by Jupiter (no Ketu co-lord).
    let spec = specialization_and_niche(&chart).expect("specialization");
    assert_eq!(spec.fifth_house_sign, ZodiacSign::Pisces);
    assert_eq!(spec.fifth_lords.len(), 1);
    assert_eq!(spec.fifth_lords[0].body, Planet::Jupiter);
    assert_eq!(spec.d10_jupiter.sign, ZodiacSign::Sagittarius);
    assert_eq!(
        spec.d10_jupiter.lookup,
        D10JupiterNiche::OpenUnconfirmed {
            sign: ZodiacSign::Sagittarius,
            niche: None
        }
    );
    assert!(!spec.citations.is_empty());

    // Personal Akshaya Tritiya: Jupiter in Cancer -> 3rd = Virgo -> Mercury
    let at = personal_akshaya_tritiya(
        &chart,
        Some(&ActivePeriods {
            md: Some(Planet::Saturn),
            ad: Some(Planet::Mercury),
            pd: Some(Planet::Venus),
        }),
    )
    .expect("personal akshaya tritiya");
    assert_eq!(at.jupiter_sign, ZodiacSign::Cancer);
    assert_eq!(at.third_from_jupiter_sign, ZodiacSign::Virgo);
    assert_eq!(at.lord, Planet::Mercury);
    assert!(at.active_md_or_ad);
    assert!(!at.active_pd);
    assert_eq!(at.pratyantardasha_scope, "open-unconfirmed");
    assert!(!at.citations.is_empty());
}

#[test]
fn test_subject_b_anchor_parity() {
    let chart = synthetic_subject_b_chart();
    assert_eq!(chart.lagna_sign(), ZodiacSign::Pisces);

    // 8-graha AK = Sun, DK = Jupiter (shallow DK 1.41°), FemaleChartGuidance attached
    let k8 = karakas_eight_graha_visti(&chart.positions, ChartGender::Female)
        .expect("8-graha karakas");
    assert_eq!(k8.status, KarakaStatus::Available);
    assert_eq!(k8.role(KarakaRole::Ak).unwrap().body, Planet::Sun);
    assert_eq!(k8.role(KarakaRole::Dk).unwrap().body, Planet::Jupiter);
    let shallow = k8.shallow_dk.as_ref().unwrap();
    assert!(shallow.flagged);
    assert_eq!(shallow.dk_body, Planet::Jupiter);
    assert!((shallow.dk_age_deg - 1.41).abs() < 1e-9);

    let guidance = k8
        .gender_caveat
        .as_ref()
        .expect("FemaleChartGuidance attached for ChartGender::Female");
    assert!(!guidance.apply_male_wife_wording);
    assert_eq!(guidance.natural_spouse_karaka, Planet::Jupiter);
    assert!(guidance.romantic_suitor_reference.contains("7th from Venus"));
    assert!(guidance.family_spouse_reference.contains("7th from Jupiter"));
    assert!(guidance.mars_note.contains("Mars"));
    assert!(guidance.dk_note.contains("gender-neutral"));
    assert!(guidance.ul_note.contains("UL"));

    // Gandanta: Jupiter Aries 1.41° flagged FireStart
    let gand = calculate_gandanta(&chart.positions, Some(chart.lagna)).expect("gandanta");
    assert_eq!(gand.flagged.len(), 1);
    assert_eq!(gand.flagged[0].body, Planet::Jupiter);
    assert_eq!(gand.flagged[0].sign, ZodiacSign::Aries);
    assert_eq!(gand.flagged[0].edge, Some(GandantaEdge::FireStart));
    assert_eq!(
        gand.flagged[0].diagnostic_flag.as_deref(),
        Some("truth-testing-knot")
    );

    // Arudhas: AL Ta H3, A4 Aq H12, A7 Sc H9, UL Ta H3
    let arudhas = arudhas_parashara_jaimini(&chart).expect("arudhas");
    assert_eq!(arudhas.al.jaimini.sign, ZodiacSign::Taurus);
    assert_eq!(arudhas.al.jaimini.house, 3);
    assert_eq!(arudhas.a4.jaimini.sign, ZodiacSign::Aquarius);
    assert_eq!(arudhas.a4.jaimini.house, 12);
    assert_eq!(arudhas.a7.jaimini.sign, ZodiacSign::Scorpio);
    assert_eq!(arudhas.a7.jaimini.house, 9);
    assert_eq!(arudhas.ul.jaimini.sign, ZodiacSign::Taurus);
    assert_eq!(arudhas.ul.jaimini.house, 3);
    assert_eq!(
        arudhas.ul.jaimini.exception,
        Some(ArudhaException::SeventhToFourth)
    );
    assert!(!arudhas
        .ul
        .dual_lordship_note
        .as_ref()
        .unwrap()
        .dual_lordship_applied);

    // D10 Jupiter = Aries (SourceNoteOnly)
    let spec = specialization_and_niche(&chart).expect("specialization");
    assert_eq!(spec.d10_jupiter.sign, ZodiacSign::Aries);
    assert_eq!(
        spec.d10_jupiter.lookup,
        D10JupiterNiche::SourceNoteOnly {
            sign: ZodiacSign::Aries,
            niche: "character, personality, strength, individual drive".to_string(),
        }
    );

    // Personal Akshaya Tritiya: Jupiter in Aries -> 3rd = Gemini -> Mercury
    let at = personal_akshaya_tritiya(
        &chart,
        Some(&ActivePeriods {
            md: Some(Planet::Jupiter),
            ad: Some(Planet::Venus),
            pd: Some(Planet::Mercury),
        }),
    )
    .expect("personal akshaya tritiya");
    assert_eq!(at.jupiter_sign, ZodiacSign::Aries);
    assert_eq!(at.third_from_jupiter_sign, ZodiacSign::Gemini);
    assert_eq!(at.lord, Planet::Mercury);
    assert!(!at.active_md_or_ad);
    assert!(at.active_pd);
}

#[test]
fn test_cross_chart_arudha_locks_and_kala_chakra_synastry_bundle() {
    let input_a = LineageSubjectInput {
        id: "subject_a".to_string(),
        chart: synthetic_subject_a_chart(),
        chart_gender: ChartGender::Male,
        active_periods: None,
    };
    let input_b = LineageSubjectInput {
        id: "subject_b".to_string(),
        chart: synthetic_subject_b_chart(),
        chart_gender: ChartGender::Female,
        active_periods: None,
    };

    let bundle = derive_lineage_bundle(&input_a, &input_b).expect("derive bundle");
    assert_eq!(bundle.schema, "noesis.vedic-lineage.v1");
    assert_eq!(bundle.source, "local-computation");
    assert_eq!(bundle.default_karaka_scheme, KarakaScheme::SevenGraha);
    assert!(bundle.policy.deterministic_anchors_win_on_conflict);
    assert!(bundle.policy.generated_narrative_is_texture_only);
    assert!(!bundle.policy.raw_birth_data_emitted);
    assert!(bundle.longevity_selector.tier.is_none());
    assert!(!bundle.citations.is_empty());

    // Cross-chart Arudha locks:
    // subject_b AL & UL -> subject_a H7; subject_a UL -> subject_b H4
    let find_lock = |from: &str, arudha: ArudhaLabel, to: &str| {
        bundle
            .cross_chart_arudhas
            .iter()
            .find(|l| l.from_subject == from && l.arudha == arudha && l.to_subject == to)
            .expect("expected lock")
    };
    assert_eq!(find_lock("subject_b", ArudhaLabel::Al, "subject_a").in_partner_house, 7);
    assert_eq!(find_lock("subject_b", ArudhaLabel::Ul, "subject_a").in_partner_house, 7);
    assert_eq!(find_lock("subject_a", ArudhaLabel::Ul, "subject_b").in_partner_house, 4);

    // Kala Chakra 8-graha synastry: MutualAnchored
    // subject_a -> subject_b: Jupiter-Jupiter same-planet + Moon <-> Jupiter sign-lord linkage
    // subject_b -> subject_a: Mercury <-> Rahu sign-lord linkage
    let syn8 = &bundle.kala_chakra_synastry.variant_8_graha_visti;
    assert_eq!(syn8.scheme, KarakaScheme::EightGrahaVisti);
    assert_eq!(syn8.asymmetry, SynastryAsymmetry::MutualAnchored);
    assert_eq!(syn8.pairs_source, "confirmed-sjc-kala-chakra-4-pairs");
    assert!(!syn8.citations.is_empty());

    let a_to_b = &syn8.links[0];
    assert_eq!(a_to_b.from_subject, "subject_a");
    assert_eq!(a_to_b.to_subject, "subject_b");
    assert!(a_to_b.same_planet);
    assert!(a_to_b.anchored);
    assert_eq!(a_to_b.link_type_ranking, "tentative-unranked-in-source");
    let sl_ab = a_to_b.sign_lord_linkage.as_ref().unwrap();
    assert!(sl_ab.ak_dispositor_opposite_dk);
    assert_eq!(sl_ab.matched_pair, Some((Planet::Moon, Planet::Jupiter)));
    assert_eq!(
        sl_ab.matched_pairs,
        vec![("Moon".to_string(), "Jupiter".to_string())]
    );

    let b_to_a = &syn8.links[1];
    assert_eq!(b_to_a.from_subject, "subject_b");
    assert_eq!(b_to_a.to_subject, "subject_a");
    assert!(!b_to_a.same_planet);
    assert!(b_to_a.anchored);
    assert_eq!(b_to_a.link_type_ranking, "tentative-unranked-in-source");
    let sl_ba = b_to_a.sign_lord_linkage.as_ref().unwrap();
    assert!(sl_ba.ak_dispositor_opposite_dk);
    assert_eq!(sl_ba.matched_pair, Some((Planet::Mercury, Planet::Rahu)));
    assert_eq!(
        sl_ba.matched_pairs,
        vec![("Mercury".to_string(), "Rahu".to_string())]
    );

    // Serde JSON roundtrip (exact equality on all discrete/structural fields; < 1e-12 on f64)
    let serialized = serde_json::to_string(&bundle).expect("serialize bundle");
    let deserialized: VedicLineageBundle =
        serde_json::from_str(&serialized).expect("deserialize bundle");
    assert_eq!(deserialized.schema, bundle.schema);
    assert_eq!(deserialized.source, bundle.source);
    assert_eq!(deserialized.default_karaka_scheme, bundle.default_karaka_scheme);
    assert_eq!(deserialized.dig_vs_kala_chakra, bundle.dig_vs_kala_chakra);
    assert_eq!(deserialized.kala_chakra_synastry, bundle.kala_chakra_synastry);
    assert_eq!(deserialized.cross_chart_arudhas, bundle.cross_chart_arudhas);
    assert_eq!(deserialized.longevity_selector, bundle.longevity_selector);
    assert_eq!(deserialized.policy, bundle.policy);
    assert_eq!(deserialized.citations, bundle.citations);
    for (orig, rt) in bundle.profiles.iter().zip(deserialized.profiles.iter()) {
        assert_eq!(rt.id, orig.id);
        assert_eq!(rt.lagna.sign, orig.lagna.sign);
        assert!((rt.lagna.longitude - orig.lagna.longitude).abs() < 1e-12);
        assert_eq!(rt.arudhas_parashara_jaimini, orig.arudhas_parashara_jaimini);
        assert_eq!(rt.personal_akshaya_tritiya, orig.personal_akshaya_tritiya);
        assert_eq!(rt.longevity_selector, orig.longevity_selector);
        assert_eq!(rt.specialization_niche.d10_jupiter.sign, orig.specialization_niche.d10_jupiter.sign);
        assert_eq!(rt.specialization_niche.d10_jupiter.lookup, orig.specialization_niche.d10_jupiter.lookup);
        assert_eq!(rt.gandanta.flagged.len(), orig.gandanta.flagged.len());
        assert_eq!(rt.gandanta.near_boundary.len(), orig.gandanta.near_boundary.len());
    }
}

#[test]
fn test_all_120_dasamsa_boundaries_and_vargas_parity() {
    for sign_idx in 0u8..12 {
        let start = if sign_idx % 2 == 0 {
            sign_idx
        } else {
            (sign_idx + 8) % 12
        };
        for div in 0u8..10 {
            let expected_sign = sign_from_index((start + div) % 12);
            let boundary_lon = (sign_idx as f64) * 30.0 + (div as f64) * 3.0;
            let mid_lon = boundary_lon + 1.5;

            let pos_boundary = dasamsa_sign(boundary_lon).expect("boundary d10");
            assert_eq!(pos_boundary.sign, expected_sign, "boundary lon={}", boundary_lon);
            assert_eq!(pos_boundary.division, div + 1);
            assert!(
                (pos_boundary.longitude - (sign_index(expected_sign) as f64) * 30.0).abs() < 1e-9
            );
            assert_eq!(calculate_dasamsa_sign(boundary_lon), expected_sign);

            let pos_mid = dasamsa_sign(mid_lon).expect("mid d10");
            assert_eq!(pos_mid.sign, expected_sign, "mid lon={}", mid_lon);
            assert_eq!(pos_mid.division, div + 1);
            assert_eq!(calculate_dasamsa_sign(mid_lon), expected_sign);

            // Epsilon snap within 1e-12 below an interior 3° boundary snaps upward, matching JS
            if div > 0 {
                let eps_below = boundary_lon - 1e-13;
                assert_eq!(
                    dasamsa_sign(eps_below).unwrap().sign,
                    expected_sign,
                    "epsilon snap at lon={}",
                    boundary_lon
                );
                assert_eq!(calculate_dasamsa_sign(eps_below), expected_sign);

                // Strictly outside epsilon stays in previous division
                let prev_sign = sign_from_index((start + div - 1) % 12);
                let clearly_below = boundary_lon - 1e-6;
                assert_eq!(dasamsa_sign(clearly_below).unwrap().sign, prev_sign);
                assert_eq!(calculate_dasamsa_sign(clearly_below), prev_sign);
            }
        }
    }

    // Wraparound & negative edge cases
    assert_eq!(dasamsa_sign(360.0).unwrap().sign, ZodiacSign::Aries);
    assert_eq!(calculate_dasamsa_sign(360.0), ZodiacSign::Aries);
    assert_eq!(dasamsa_sign(-1e-16).unwrap().sign, ZodiacSign::Aries);
    assert_eq!(calculate_dasamsa_sign(-1e-16), ZodiacSign::Aries);
    assert!(dasamsa_sign(f64::NAN).is_err());
    assert!(dasamsa_sign(f64::INFINITY).is_err());
}

#[test]
fn test_karaka_degree_tie_guard_both_schemes() {
    let tied_classical = GrahaPositions {
        sun: 15.0,
        moon: 45.0 + 5e-10, // within 1e-9 of Sun's 15° in sign
        mars: 70.0,
        mercury: 100.0,
        jupiter: 132.0,
        venus: 170.0,
        saturn: 205.0,
        rahu: 250.0,
        ketu: 70.0,
    };

    let r7 = karakas_seven_graha(&tied_classical, ChartGender::Unspecified).unwrap();
    assert_eq!(r7.status, KarakaStatus::UnresolvedDegreeTie);
    assert!(r7.roles.is_empty());
    assert!(r7.shallow_dk.is_none());
    assert_eq!(r7.ranked.len(), 7);

    let r8 = karakas_eight_graha_visti(&tied_classical, ChartGender::Female).unwrap();
    assert_eq!(r8.status, KarakaStatus::UnresolvedDegreeTie);
    assert!(r8.roles.is_empty());
    assert!(r8.shallow_dk.is_none());
    assert!(r8.gender_caveat.is_some());

    // Rahu reversed tie: Sun at 10.0° and Rahu at 20.0° (reversed age = 10.0°)
    let tied_rahu = GrahaPositions {
        sun: 10.0,
        moon: 42.0,
        mars: 75.0,
        mercury: 108.0,
        jupiter: 141.0,
        venus: 174.0,
        saturn: 207.0,
        rahu: 260.0, // Sagittarius 20.0° -> reversed age = 10.0°
        ketu: 80.0,
    };
    // 7-graha does NOT include Rahu, so 7-graha is Available while 8-graha detects the tie!
    assert_eq!(
        karakas_seven_graha(&tied_rahu, ChartGender::Unspecified)
            .unwrap()
            .status,
        KarakaStatus::Available
    );
    assert_eq!(
        karakas_eight_graha_visti(&tied_rahu, ChartGender::Unspecified)
            .unwrap()
            .status,
        KarakaStatus::UnresolvedDegreeTie
    );
}

#[test]
fn test_bphs_29_4_arudha_exceptions_all_four_cases() {
    let base = GrahaPositions {
        sun: 10.0,
        moon: 40.0,
        mars: 10.0,     // Aries (sign 0)
        mercury: 70.0,
        jupiter: 100.0,
        venus: 130.0,
        saturn: 160.0,
        rahu: 190.0,
        ketu: 10.0,
    };

    // 1) Lord in same sign (distance 0, offset 0) -> SameToTenth (Capricorn, 10th from Aries)
    let p1 = calculate_arudha(ZodiacSign::Aries, ZodiacSign::Aries, &base).unwrap();
    assert_eq!(p1.raw_sign, ZodiacSign::Aries);
    assert_eq!(p1.sign, ZodiacSign::Capricorn);
    assert_eq!(p1.exception, Some(ArudhaException::SameToTenth));

    // 2) Lord in 7th from source (distance 6, raw = source, offset 0) -> SameToTenth (Capricorn)
    let mut mars_7th = base;
    mars_7th.mars = 190.0; // Libra (7th from Aries)
    let p2 = calculate_arudha(ZodiacSign::Aries, ZodiacSign::Aries, &mars_7th).unwrap();
    assert_eq!(p2.raw_sign, ZodiacSign::Aries);
    assert_eq!(p2.sign, ZodiacSign::Capricorn);
    assert_eq!(p2.exception, Some(ArudhaException::SameToTenth));

    // 3) Lord in 4th from source (distance 3, raw = Libra 7th, offset 6) -> SeventhToFourth (Cancer)
    let mut mars_4th = base;
    mars_4th.mars = 100.0; // Cancer (4th from Aries)
    let p3 = calculate_arudha(ZodiacSign::Aries, ZodiacSign::Aries, &mars_4th).unwrap();
    assert_eq!(p3.raw_sign, ZodiacSign::Libra);
    assert_eq!(p3.sign, ZodiacSign::Cancer);
    assert_eq!(p3.exception, Some(ArudhaException::SeventhToFourth));

    // 4) Lord in 10th from source (distance 9, raw = Libra 7th, offset 6) -> SeventhToFourth (Cancer)
    let mut mars_10th = base;
    mars_10th.mars = 280.0; // Capricorn (10th from Aries)
    let p4 = calculate_arudha(ZodiacSign::Aries, ZodiacSign::Aries, &mars_10th).unwrap();
    assert_eq!(p4.raw_sign, ZodiacSign::Libra);
    assert_eq!(p4.sign, ZodiacSign::Cancer);
    assert_eq!(p4.exception, Some(ArudhaException::SeventhToFourth));
}

#[test]
fn test_all_nine_dig_and_kala_chakra_directions_and_pairs() {
    let overlay = dig_vs_kala_overlay();
    assert_eq!(overlay.entries.len(), 9);
    assert!(!overlay.citations.is_empty());

    let expected = [
        (ChakraDirection::East, Planet::Sun, Planet::Sun, Some(Planet::Venus)),
        (ChakraDirection::SouthEast, Planet::Venus, Planet::Mars, Some(Planet::Saturn)),
        (ChakraDirection::South, Planet::Mars, Planet::Jupiter, Some(Planet::Moon)),
        (ChakraDirection::SouthWest, Planet::Rahu, Planet::Mercury, Some(Planet::Rahu)),
        (ChakraDirection::West, Planet::Saturn, Planet::Venus, Some(Planet::Sun)),
        (ChakraDirection::NorthWest, Planet::Moon, Planet::Saturn, Some(Planet::Mars)),
        (ChakraDirection::North, Planet::Mercury, Planet::Moon, Some(Planet::Jupiter)),
        (ChakraDirection::NorthEast, Planet::Jupiter, Planet::Rahu, Some(Planet::Mercury)),
        (ChakraDirection::Center, Planet::Ketu, Planet::Ketu, None),
    ];

    for (entry, (dir, dig, kala, opp)) in overlay.entries.iter().zip(expected.iter()) {
        assert_eq!(entry.direction, *dir);
        assert_eq!(entry.dig_graha, *dig);
        assert_eq!(entry.kala_graha, *kala);
        assert_eq!(entry.kala_opposite, *opp);
        assert_eq!(dig_chakra_graha(*dir), *dig);
        assert_eq!(kala_chakra_graha(*dir), *kala);
    }

    // Opposite symmetry across all 4 confirmed pairs
    for (a, b) in [
        (Planet::Sun, Planet::Venus),
        (Planet::Mars, Planet::Saturn),
        (Planet::Jupiter, Planet::Moon),
        (Planet::Mercury, Planet::Rahu),
    ] {
        assert_eq!(kala_chakra_opposite(a), Some(b));
        assert_eq!(kala_chakra_opposite(b), Some(a));
    }
    assert_eq!(kala_chakra_opposite(Planet::Ketu), None);
}

#[test]
fn test_fifth_lord_axis_and_12_sign_d10_jupiter_table() {
    // Aries Lagna -> H5 = Leo (lord Sun)
    // Put Sun in Pisces (H12) -> LineagePreservation
    let chart_h12 = LineageChart::new(
        10.0,
        GrahaPositions {
            sun: 340.0, // Pisces -> H12 from Aries
            moon: 40.0,
            mars: 70.0,
            mercury: 100.0,
            jupiter: 130.0,
            venus: 160.0,
            saturn: 190.0,
            rahu: 220.0,
            ketu: 40.0,
        },
    )
    .unwrap();
    let spec_h12 = specialization_and_niche(&chart_h12).unwrap();
    assert_eq!(spec_h12.fifth_house_sign, ZodiacSign::Leo);
    assert_eq!(spec_h12.fifth_lords.len(), 1);
    assert_eq!(spec_h12.fifth_lords[0].house, 12);
    assert_eq!(
        spec_h12.fifth_lords[0].axis_signal,
        FifthLordAxisSignal::LineagePreservation
    );

    // Put Sun in Gemini (H3) -> OriginalNicheSynthesis
    let mut chart_h3 = chart_h12;
    chart_h3.positions.sun = 75.0; // Gemini -> H3 from Aries
    let spec_h3 = specialization_and_niche(&chart_h3).unwrap();
    assert_eq!(spec_h3.fifth_lords[0].house, 3);
    assert_eq!(
        spec_h3.fifth_lords[0].axis_signal,
        FifthLordAxisSignal::OriginalNicheSynthesis
    );

    // Put Sun in Aries (H1) -> Neutral
    let mut chart_h1 = chart_h12;
    chart_h1.positions.sun = 12.0;
    let spec_h1 = specialization_and_niche(&chart_h1).unwrap();
    assert_eq!(spec_h1.fifth_lords[0].axis_signal, FifthLordAxisSignal::Neutral);

    // Verify all 12 D10 Jupiter niche entries: exactly 4 SourceNoteOnly, 8 OpenUnconfirmed
    let table = d10_jupiter_niche_table();
    assert_eq!(table.len(), 12);
    let populated: Vec<ZodiacSign> = table
        .iter()
        .filter(|e| !e.is_open_unconfirmed())
        .map(D10JupiterNiche::sign)
        .collect();
    assert_eq!(
        populated,
        vec![
            ZodiacSign::Aries,
            ZodiacSign::Leo,
            ZodiacSign::Scorpio,
            ZodiacSign::Capricorn
        ]
    );
    for entry in &table {
        if entry.is_open_unconfirmed() {
            assert!(entry.niche().is_none());
        } else {
            assert!(entry.niche().is_some_and(|s| !s.is_empty()));
        }
    }
    assert!(lookup_d10_jupiter_niche(ZodiacSign::Sagittarius).is_open_unconfirmed());
}

#[test]
fn test_longevity_selector_spec_invariants() {
    let spec = LongevitySelectorSpec::default();
    assert_eq!(spec.status, "spec-only-not-emitted");
    assert!(spec.tier.is_none());
    assert_eq!(spec.guardrail, "non-medical-non-mortality");
    assert_eq!(
        spec.prohibited_outputs,
        vec![
            "lifespan_years",
            "death_date",
            "mortality_prediction",
            "medical_diagnosis"
        ]
    );
    assert!(!spec.citations.is_empty());

    let json = serde_json::to_value(&spec).expect("serialize longevity spec");
    assert_eq!(json["status"], "spec-only-not-emitted");
    assert!(json["tier"].is_null());
    assert_eq!(json["guardrail"], "non-medical-non-mortality");
}

#[test]
fn test_input_validation_guards() {
    let mut chart = synthetic_subject_a_chart();
    chart.lagna = 360.0;
    assert!(chart.validate().is_err());

    chart.lagna = -1.0;
    assert!(chart.validate().is_err());

    chart.lagna = f64::NAN;
    assert!(chart.validate().is_err());

    let input_a = LineageSubjectInput {
        id: "subject_a".to_string(),
        chart: synthetic_subject_a_chart(),
        chart_gender: ChartGender::Unspecified,
        active_periods: None,
    };
    // Duplicate IDs rejected
    assert!(derive_lineage_bundle(&input_a, &input_a).is_err());

    // Empty ID rejected
    let empty_id = LineageSubjectInput {
        id: "   ".to_string(),
        chart: synthetic_subject_b_chart(),
        chart_gender: ChartGender::Unspecified,
        active_periods: None,
    };
    assert!(derive_lineage_bundle(&input_a, &empty_id).is_err());
}

#[test]
fn test_canonical_eight_graha_karaka_order_pik_is_fifth() {
    // Distinct descending ages:
    // 1 AK: Jupiter (29.76), 2 AmK: Sun (26.35), 3 BK: Venus (22.10), 4 MK: Mercury (18.40),
    // 5 PiK: Moon (14.50), 6 PK: Mars (11.20), 7 GK: Saturn (7.05), 8 DK: Rahu (5.18)
    let chart = synthetic_subject_a_chart();
    let k8 = karakas_eight_graha_visti(&chart.positions, ChartGender::Unspecified)
        .expect("8-graha karakas");
    assert_eq!(k8.status, KarakaStatus::Available);

    let expected = [
        (KarakaRole::Ak, Planet::Jupiter),
        (KarakaRole::Amk, Planet::Sun),
        (KarakaRole::Bk, Planet::Venus),
        (KarakaRole::Mk, Planet::Mercury),
        (KarakaRole::Pik, Planet::Moon),
        (KarakaRole::Pk, Planet::Mars),
        (KarakaRole::Gk, Planet::Saturn),
        (KarakaRole::Dk, Planet::Rahu),
    ];
    assert_eq!(KarakaRole::ROLES_8[4], KarakaRole::Pik);
    for (idx, (role, expected_body)) in expected.iter().enumerate() {
        let entry = k8.role(*role).expect("role present");
        assert_eq!(entry.body, *expected_body, "rank {} ({})", idx + 1, role.as_str());
        assert_eq!(k8.ranked[idx].body, *expected_body);
    }
}

#[test]
fn test_bphs_46_157_fifth_lord_dual_lordship_only_scorpio_and_aquarius() {
    let base_positions = synthetic_subject_a_chart().positions;

    // Scorpio Lagna -> 5th = Pisces -> solely Jupiter (no Ketu co-lord)
    let scorpio_lagna = LineageChart::new(222.11, base_positions).unwrap();
    let spec_pisces = specialization_and_niche(&scorpio_lagna).unwrap();
    assert_eq!(spec_pisces.fifth_house_sign, ZodiacSign::Pisces);
    let pisces_lords: Vec<Planet> = spec_pisces.fifth_lords.iter().map(|e| e.body).collect();
    assert_eq!(pisces_lords, vec![Planet::Jupiter]);

    // Cancer Lagna -> 5th = Scorpio -> [Mars, Ketu]
    let cancer_lagna = LineageChart::new(100.0, base_positions).unwrap();
    let spec_scorpio = specialization_and_niche(&cancer_lagna).unwrap();
    assert_eq!(spec_scorpio.fifth_house_sign, ZodiacSign::Scorpio);
    let scorpio_lords: Vec<Planet> = spec_scorpio.fifth_lords.iter().map(|e| e.body).collect();
    assert_eq!(scorpio_lords, vec![Planet::Mars, Planet::Ketu]);

    // Libra Lagna -> 5th = Aquarius -> [Saturn, Rahu]
    let libra_lagna = LineageChart::new(190.0, base_positions).unwrap();
    let spec_aquarius = specialization_and_niche(&libra_lagna).unwrap();
    assert_eq!(spec_aquarius.fifth_house_sign, ZodiacSign::Aquarius);
    let aquarius_lords: Vec<Planet> = spec_aquarius.fifth_lords.iter().map(|e| e.body).collect();
    assert_eq!(aquarius_lords, vec![Planet::Saturn, Planet::Rahu]);
}

#[test]
fn test_dasamsa_upper_sign_epsilon_boundary_snap() {
    // 59.9999999999999° is within 1e-12 of 60° (Gemini 0°), must snap to Gemini div 1 (NOT Libra!)
    let d = dasamsa_sign(59.9999999999999_f64).expect("upper sign boundary snap");
    assert_eq!(d.sign, ZodiacSign::Gemini);
    assert_eq!(d.division, 1);
    assert!((d.longitude - 60.0).abs() < 1e-9);
    assert_eq!(calculate_dasamsa_sign(59.9999999999999_f64), ZodiacSign::Gemini);

    // 359.9999999999999° wraps cleanly to Aries div 1 (0°)
    let wrap = dasamsa_sign(359.9999999999999_f64).expect("360 wrap snap");
    assert_eq!(wrap.sign, ZodiacSign::Aries);
    assert_eq!(wrap.division, 1);
    assert!((wrap.longitude - 0.0).abs() < 1e-9);
    assert_eq!(calculate_dasamsa_sign(359.9999999999999_f64), ZodiacSign::Aries);

    // Every upper-sign boundary (s+1)*30 - 1e-13 snaps cleanly to next sign's div 1
    for s in 0u8..12 {
        let next_s = (s + 1) % 12;
        let expected_start = if next_s % 2 == 0 {
            next_s
        } else {
            (next_s + 8) % 12
        };
        let expected = sign_from_index(expected_start);
        let lon = ((s + 1) as f64) * 30.0 - 1e-13;
        let pos = dasamsa_sign(lon).unwrap();
        assert_eq!(pos.sign, expected, "upper-sign snap for sign {}", s);
        assert_eq!(pos.division, 1);
        assert_eq!(calculate_dasamsa_sign(lon), expected);
    }

    // Non-finite floats guarded cleanly
    assert!(dasamsa_sign(f64::NAN).is_err());
    assert!(dasamsa_sign(f64::NEG_INFINITY).is_err());
    assert_eq!(calculate_dasamsa_sign(f64::NAN), ZodiacSign::Aries);
    assert_eq!(calculate_dasamsa_sign(f64::INFINITY), ZodiacSign::Aries);
}

#[test]
fn test_gandanta_exact_ten_thirds_float64_boundaries() {
    // Exact 26°40′ Scorpio (210 + 80/3) and 3°20′ Sagittarius (240 + 10/3)
    let scorpio_edge = gandanta_point(Planet::Moon, 210.0 + 80.0 / 3.0).unwrap();
    assert!(scorpio_edge.in_gandanta);
    assert_eq!(scorpio_edge.sign, ZodiacSign::Scorpio);
    assert_eq!(scorpio_edge.edge, Some(GandantaEdge::WaterEnd));
    assert_eq!(
        scorpio_edge.diagnostic_flag.as_deref(),
        Some("truth-testing-knot")
    );

    let sag_edge = gandanta_point(Planet::Mars, 240.0 + 10.0 / 3.0).unwrap();
    assert!(sag_edge.in_gandanta);
    assert_eq!(sag_edge.sign, ZodiacSign::Sagittarius);
    assert_eq!(sag_edge.edge, Some(GandantaEdge::FireStart));
    assert_eq!(
        sag_edge.diagnostic_flag.as_deref(),
        Some("truth-testing-knot")
    );

    // Verify the remaining two water/fire junctions as well
    assert!(gandanta_point(Planet::Sun, 90.0 + 80.0 / 3.0).unwrap().in_gandanta);
    assert!(gandanta_point(Planet::Sun, 120.0 + 10.0 / 3.0).unwrap().in_gandanta);
    assert!(gandanta_point(Planet::Sun, 330.0 + 80.0 / 3.0).unwrap().in_gandanta);
    assert!(gandanta_point(Planet::Sun, 10.0 / 3.0).unwrap().in_gandanta);
}

#[test]
fn test_kala_chakra_unavailable_dual_matched_pairs_and_ketu_wheel_exclusion() {
    // 1) Degree tie -> SynastryAsymmetry::Unavailable (never Unlinked)
    let mut tied_a = synthetic_subject_a_chart();
    tied_a.positions.moon = 116.35; // exact tie in sign degree (26.35°) with Sun
    let chart_b = synthetic_subject_b_chart();
    let syn_tie = kala_chakra_synastry(
        "subject_a",
        &tied_a,
        "subject_b",
        &chart_b,
        KarakaScheme::EightGrahaVisti,
    )
    .expect("synastry returns Unavailable rather than error");
    assert_eq!(syn_tie.asymmetry, SynastryAsymmetry::Unavailable);
    assert_eq!(syn_tie.links[0].status, KalaChakraLinkStatus::Unavailable);
    assert_eq!(syn_tie.links[1].status, KalaChakraLinkStatus::Unavailable);

    // 2) Dual dispositor match + Ketu co-occupying AK's sign:
    // Chart X: AK = Sun in Cancer (dispositor = Moon), Ketu also in Cancer (center axis),
    //          Mars also in Cancer (wheel body).
    // Chart Y: DK = Jupiter in Taurus (dispositor = Venus).
    // Check X -> Y:
    //   - ak_dispositor (Moon) opposite dk (Jupiter) -> true: ("Moon", "Jupiter")
    //   - dk_dispositor (Venus) opposite ak (Sun) -> true: ("Venus", "Sun")
    //   -> BOTH pairs must appear in matched_pairs!
    //   - bodies_with_ak contains Ketu & Mars; wheel_bodies_with_ak excludes Ketu!
    let chart_x = LineageChart::new(
        10.0,
        GrahaPositions {
            sun: 118.0,     // Cancer 28° (AK)
            moon: 45.0,     // Taurus 15°
            mars: 102.0,    // Cancer 12° (co-occupies AK sign, wheel body)
            mercury: 79.0,  // Gemini 19°
            jupiter: 136.0, // Leo 16°
            venus: 171.0,   // Virgo 21°
            saturn: 190.0,  // Libra 10°
            rahu: 295.0,    // Capricorn 25° (reversed age 5° -> DK)
            ketu: 115.0,    // Cancer 25° (co-occupies AK sign, excluded from wheel_bodies_with_ak)
        },
    )
    .unwrap();
    let chart_y = LineageChart::new(
        10.0,
        GrahaPositions {
            sun: 145.0,     // Leo 25° (AK)
            moon: 199.0,    // Libra 19°
            mars: 164.0,    // Virgo 14°
            mercury: 129.0, // Leo 9°
            jupiter: 31.5,  // Taurus 1.5° (DK, dispositor = Venus opposite Sun!)
            venus: 231.0,   // Scorpio 21°
            saturn: 256.0,  // Sagittarius 16°
            rahu: 322.0,    // Aquarius 22° (reversed age 8°)
            ketu: 142.0,    // Leo 22°
        },
    )
    .unwrap();

    let syn_dual = kala_chakra_synastry(
        "subject_x",
        &chart_x,
        "subject_y",
        &chart_y,
        KarakaScheme::EightGrahaVisti,
    )
    .unwrap();
    let x_to_y = &syn_dual.links[0];
    let sl = x_to_y.sign_lord_linkage.as_ref().unwrap();
    assert!(sl.ak_dispositor_opposite_dk);
    assert!(sl.dk_dispositor_opposite_ak);
    assert_eq!(
        sl.matched_pairs,
        vec![
            ("Moon".to_string(), "Jupiter".to_string()),
            ("Venus".to_string(), "Sun".to_string()),
        ]
    );
    let cm = x_to_y.conjunction_modifiers.as_ref().unwrap();
    assert!(cm.bodies_with_ak.contains(&Planet::Ketu));
    assert!(cm.bodies_with_ak.contains(&Planet::Mars));
    assert!(!cm.wheel_bodies_with_ak.contains(&Planet::Ketu));
    assert!(cm.wheel_bodies_with_ak.contains(&Planet::Mars));
}

#[test]
fn test_verified_classical_sutra_and_shloka_citations_across_modules() {
    let chart_a = synthetic_subject_a_chart();
    let chart_b = synthetic_subject_b_chart();

    let k8_female = karakas_eight_graha_visti(&chart_b.positions, ChartGender::Female).unwrap();
    assert!(k8_female
        .citations
        .iter()
        .any(|c| c.reference == "JUS 1.1.10-18; BPHS 32.1-5" && c.status == ProvenanceStatus::TextuallyConfirmed));
    assert!(k8_female
        .citations
        .iter()
        .any(|c| c.reference.contains("JUS 1.1.18") && c.status == ProvenanceStatus::ParamparaOral));
    assert!(k8_female.citations.iter().any(|c| {
        c.reference == "BPHS Ch. 80 (Stri Jataka); JUS 1.1.18, 1.4.1-3"
            && c.status == ProvenanceStatus::TextuallyConfirmed
    }));

    let arudhas = arudhas_parashara_jaimini(&chart_a).unwrap();
    assert!(arudhas.citations.iter().any(|c| {
        c.reference == "BPHS 29.1-5, 30.1-6; JUS 1.1.29-31, 1.4.1-3"
            && c.status == ProvenanceStatus::TextuallyConfirmed
    }));
    assert!(arudhas.citations.iter().any(|c| {
        c.reference == "BPHS 46.157; JUS 2.3.5-14"
            && c.note.contains("SjvcDiscardInSign")
            && c.note.contains("OwnSignStronger")
    }));

    let spec = specialization_and_niche(&chart_a).unwrap();
    assert!(spec
        .citations
        .iter()
        .any(|c| c.reference == "BPHS 6.13-14" && c.status == ProvenanceStatus::TextuallyConfirmed));

    let gand = calculate_gandanta(&chart_a.positions, Some(chart_a.lagna)).unwrap();
    assert!(gand.citations.iter().any(|c| {
        c.reference == "BPHS Ch. 92/94; Muhurta Chintamani Ch. 2"
            && c.status == ProvenanceStatus::TextuallyConfirmed
    }));
    assert!(gand.citations.iter().any(|c| {
        c.reference == "Mantra Shastra / Sri Vidya" && c.status == ProvenanceStatus::ParamparaOral
    }));

    let chakra = dig_vs_kala_overlay();
    assert!(chakra.citations.iter().any(|c| {
        c.reference.contains("Ashta-Dik")
            && c.reference.contains("BPHS 3.35")
            && c.reference.contains("Narada Purana / Sanjay Rath Ashtadala Padma")
            && c.status == ProvenanceStatus::ParamparaOral
    }));

    let timing = personal_akshaya_tritiya(&chart_a, None).unwrap();
    assert!(timing.citations.iter().any(|c| {
        c.reference == "SJVC Acchadana Drishti (3rd from natal Jupiter)"
            && c.status == ProvenanceStatus::ParamparaOral
    }));

    let longevity = LongevitySelectorSpec::default();
    assert!(longevity.tier.is_none());
    assert!(longevity.citations.iter().any(|c| {
        c.reference
            == "BPHS 43.31-39; JUS 2.1.1-66; Charaka Indriya Sthana / Prasna Marga (Niyata/Aniyata)"
            && c.status == ProvenanceStatus::ParamparaOral
    }));
}
