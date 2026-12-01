# Railway: move off config-as-code files

Status: planned, owner-approved on 2026-12-01 ("migrate this week, staging first").
Nothing in this runbook has been run yet.

## Why

Railway no longer reads `railway.toml` / `railway.json` after the config-as-code cutoff.
The cutoff date is not settled:

- Railway's docs (`docs.railway.com/config-as-code`) give **2027-01-01** as the hard cutoff.
- A Railway staff reply on Central Station says the files stop being read on **2026-12-01**.

Running deployments keep running either way. The risk is the **next deploy** of each
service: once the file is no longer read, its build and deploy settings no longer apply.
For the Rust API that includes `dockerfilePath = "Dockerfile.prod"`, which Railway would
not find by its default name. **Hold Selemene deploys until each service is cut over.**

## Services that read a config file today

| Service | Config file | Settings it carries |
|---|---|---|
| `Selemene-engine` (Rust API) | `/railway.toml` | `DOCKERFILE`, `Dockerfile.prod`, watch patterns, healthcheck `/health/live` (300 s), restart `ON_FAILURE` ×3, memory 1024 MB, 1 vCPU |
| `ts-engines` | `/ts-engines/railway.toml` **and** `/ts-engines/railway.json` | They disagree: the `.toml` says `NIXPACKS` (with a `dockerfilePath`), the `.json` says `DOCKERFILE`. Healthcheck `/health` (60 s), restart `ON_FAILURE` ×3, 1 replica, no sleep |
| `biofield-cv-service`, `mediapipe-service` | `/python-services/railway.toml` (shared) | `DOCKERFILE`, `Dockerfile.sidecar`, healthcheck `/health` (120 s), restart `ON_FAILURE` ×3. `RUNTIME-CAPABILITY-EVIDENCE.md` names `Dockerfile.biofield` instead; check what the service actually builds |
| `noesis-daily-witness` (other repo) | `noesis-daily/deploy/witness-railway/railway.toml` | `DOCKERFILE`, `Dockerfile`, restart `NEVER` |

Which file a service really uses is the **Config File path** in its Railway settings.
Step 2 below records it; do not assume from this table.

## Why the new file is not written by hand

The new format is `.railway/railway.ts` (TypeScript, `npm install railway`). Its documented
reference does not cover builder, `dockerfilePath`, watch patterns, restart policy, sleep or
resource limits. It also has a sharp edge: in single-file mode, **a resource left out of the
file is deleted on the next apply**, Postgres and Redis included. So the file must come from
`railway config migrate`, which reads the live project, and every plan must be read before
it is applied.

## Steps (run on the Mac, Railway CLI signed in)

Do staging completely, then production. One service at a time is fine.

1. `railway login`, then `railway link` to the Selemene project and the **staging** environment.
2. Record the current state: `railway config migrate status`, plus a screenshot or copy of
   each service's build and deploy settings. This is the rollback reference.
3. `railway config migrate` (preview only; writes nothing). Check that the preview keeps
   `Dockerfile.prod`, `Dockerfile.sidecar`, healthcheck paths and timeouts, restart policy
   and resource limits. Settle the `ts-engines` builder (Dockerfile is what both docs and
   `RAILWAY.md` assume).
4. `railway config migrate --apply` writes `.railway/railway.ts`. It does not change any
   service. Commit it on a branch and open a PR so the file is reviewed.
5. Make sure the file cannot delete undeclared resources. Either declare everything
   (Postgres, `noesis-redis`, all services) or scope it with
   `export const partial = "selemene";` and check what that partial claims.
   Variables the CLI cannot see must be `preserve()`.
6. `railway config migrate cutover` for staging. This only clears the Config File path; it
   does not change settings or start a deploy.
7. `railway config plan`. Stop if the plan deletes a service, a volume, Postgres, Redis or a
   variable, or touches anything outside Selemene.
8. `railway config apply`, then redeploy staging.
9. Check staging: `GET /health/live`, `GET /api/v1/engines` lists all 19, `GET
   /health/dependencies` shows both Python sidecars and ts-engines. Compare build logs with
   step 2 (same Dockerfile, same resources).
10. Repeat steps 1, 2, 6 to 9 with `railway link` on **production**.
11. Only after both cutovers: delete the old files (`railway config migrate --apply
    --delete-files`, or by hand) and push that deletion. Pushing the deletion before cutover
    makes the build fail with "config file not found".
12. Update `docs/deployment/RAILWAY.md`, which still names `railway.ts-engines.toml`.

Rollback for a service before step 11: `railway config migrate undo` restores the Config
File path, and the old file is still in the commit.

The `noesis-daily-witness` service follows the same steps from the noesis-daily repo. It runs
on a schedule with restart `NEVER`, so check one scheduled run after its cutover.
