#!/bin/bash
# Keycloak federation proof driver; moved to Study as a reference artifact, no longer run and repairing no path.
#
# Copyright 2026 Scale Invariant, Inc.
# SPDX-License-Identifier: Apache-2.0
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.
#
# Author: Brad Hyslop <bhyslop@scaleinvariant.org>
#
# fdkyclk-proof.sh — ride-or-die proof driver (heat ridge ₢BfAAH).
#
# Proves, from a clean headless shell, that a Keycloak-minted OIDC id_token
# federates into GCP via uploaded JWKS and dons a mantle. Reproducible and
# idempotent: re-running advances/confirms rather than duplicating. This is the
# PROOF-STAGE ancestor of the deferred rbx_ establishment/accessor units — NOT
# yet BCG-productized.
#
# Run from the repository root:  bash rbmm_moorings/rben_fdkyclk/fdkyclk-proof.sh
# Prereqs: fdkyclk crucible charged (tt/rbw-cC.Charge.fdkyclk.sh); payor
# credential installed (tt/rbw-gPI...); gcloud + jq + python3 on PATH.
#
# PROVISIONAL NAMES (pending the pre-wrap naming reconsideration):
#   pool=fdkyclk-test  provider=keycloak  client=fdkyclk-gcp  issuer=https://fdkyclk.test
# The realm is now fully BAKED (fdkyclk-realm.json, --import-realm): client, audience
# mapper, RFC 7523 asserting trust, federated-linked user, and frontendUrl are all
# declarative DATA, so configure_realm is gone (no runtime admin-REST). The token is
# minted via the RFC 7523 JWT Authorization Grant, signed with the committed test
# asserter key (fdkyclk-asserter-key.pem). Contract: RBSFK / rbsfd_realm.
#
# Stage B brevet is payor-DIRECT, not via rbgp_brevet: the real admission verbs
# assume the single manor pool (spike-office-test), so admitting a subject in the
# separate fdkyclk-test pool needs multiplicity-aware verbs — a separate build
# unit. The proof grants the IAM directly to prove the don+call chain.

set -euo pipefail

# ---- constants ----
KC=http://localhost:8088
REALM=fdkyclk
KC_CLIENT=fdkyclk-gcp
KC_CLIENT_SECRET=fdkyclk-test-secret
# RFC 7523 asserting key (committed caged test scaffolding; its public half is baked into
# the realm as publicKeySignatureVerifier). The realm links the federate user to the
# asserter IdP, so an assertion carrying ASSERTER_SUB resolves to that user.
ASSERTER_KEY=rbmm_moorings/rben_fdkyclk/fdkyclk-asserter-key.pem
ASSERTER_KID=fdkyclk-asserter-key-1
ASSERTER_ISSUER=https://fdkyclk-asserter.test
ASSERTER_SUB=fdkyclk-ext-subject-001
FRONTEND_URL=https://fdkyclk.test                       # GCP requires an https issuer; never resolved (uploaded JWKS)
GCP_ORG=247899326218
GCP_POOL=fdkyclk-test
GCP_PROVIDER=keycloak
GCP_AUDIENCE=fdkyclk-gcp                                 # GCP --client-id; must equal the id_token aud
ATTR_MAPPING="google.subject=assertion.sub"
ISSUER="${FRONTEND_URL}/realms/${REALM}"
JWKS_FILE=/tmp/fdkyclk-jwks.json
RBRP=rbmm_moorings/rbrp.env
RBRO=../station-files/secrets/payor/rbro.env
RBRD=rbmm_moorings/rbrd.env
MANTLE=director

[ -d rbmm_moorings ] || { echo "ERROR: run from the repository root"; exit 1; }

say() { printf '\n=== %s ===\n' "$*"; }
val() { grep -E "^$1=" "$2" | head -1 | cut -d= -f2- | sed "s/^[\"']//; s/[\"']\$//"; }
b64url() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }

# Stage B (don) — depot facts of the levied depot, read from the depot regime (rbrd.env).
# Project derivation copied from RBGC_depot_project_infix (Tools/rbk/rbg0/rbgc_constants.sh)
# and RBDC_DEPOT_PROJECT_ID (Tools/rbk/rbd0/rbdc_derived.sh): prefix, then "d-", then moniker.
z_depot_prefix=$(val RBRD_CLOUD_PREFIX "$RBRD" || true)
z_depot_moniker=$(val RBRD_DEPOT_MONIKER "$RBRD" || true)
DEPOT_REGION=$(val RBRD_GCP_REGION "$RBRD" || true)
[ -n "${z_depot_prefix}" ] && [ -n "${z_depot_moniker}" ] && [ -n "${DEPOT_REGION}" ] \
  || { echo "ERROR: RBRD_CLOUD_PREFIX, RBRD_DEPOT_MONIKER or RBRD_GCP_REGION missing in rbmm_moorings/rbrd.env"; exit 1; }
DEPOT_PROJECT="${z_depot_prefix}d-${z_depot_moniker}"
MANTLE_SA="rbma-${MANTLE}@${DEPOT_PROJECT}.iam.gserviceaccount.com"

# ---- payor access token (OAuth refresh-token exchange; never echoes secrets) ----
# The secrets ride jq's environment by command prefix, and the body jq composes in
# memory reaches curl through a pipe: no secret stands in any process's arguments.
payor_token() {
  local z_cid zSECRET_csec zSECRET_rtok
  z_cid=$(val RBRP_OAUTH_CLIENT_ID "$RBRP")
  zSECRET_csec=$(val RBRO_zSECRET_CLIENT_SECRET  "$RBRO")
  zSECRET_rtok=$(val RBRO_zSECRET_REFRESH_TOKEN  "$RBRO")
  Z_CID="${z_cid}" Z_CSEC="${zSECRET_csec}" Z_RTOK="${zSECRET_rtok}" \
    jq -nr '"client_id=\(env.Z_CID|@uri)&client_secret=\(env.Z_CSEC|@uri)&refresh_token=\(env.Z_RTOK|@uri)&grant_type=refresh_token"' \
    | curl -s https://oauth2.googleapis.com/token --data @- \
    | jq -r '.access_token // empty'
}

fetch_jwks() {
  # GCP's uploaded-JWKS parser is strict — strip Keycloak's x5c/x5t cert fields
  # down to the standard RSA public-key JWK members (kty/kid/use/alg/n/e), else
  # GCP rejects with a misleading "Only RSA, EC key types are supported".
  curl -s "$KC/realms/$REALM/protocol/openid-connect/certs" \
    | jq '{keys: [.keys[] | select(.use=="sig") | {kty, use, kid, alg, n, e}]}' > "$JWKS_FILE"
  jq -c '.keys[] | {kid,alg,use}' "$JWKS_FILE"
}

# ---- ensure GCP pool + programmatic provider (idempotent) ----
ensure_gcp_provider() {
  export CLOUDSDK_AUTH_ACCESS_TOKEN; CLOUDSDK_AUTH_ACCESS_TOKEN=$(payor_token)
  [ -n "$CLOUDSDK_AUTH_ACCESS_TOKEN" ] || { echo "no payor token"; return 1; }

  if gcloud iam workforce-pools describe "$GCP_POOL" --location=global >/dev/null 2>&1; then
    echo "pool $GCP_POOL exists"
  else
    gcloud iam workforce-pools create "$GCP_POOL" --organization="$GCP_ORG" --location=global \
      --display-name="fdkyclk Keycloak caged test" \
      --description="Provisional caged programmatic test trust (ride-or-die proof); name pending."
  fi

  if gcloud iam workforce-pools providers describe "$GCP_PROVIDER" \
        --workforce-pool="$GCP_POOL" --location=global >/dev/null 2>&1; then
    echo "provider $GCP_PROVIDER exists"
  else
    gcloud iam workforce-pools providers create-oidc "$GCP_PROVIDER" \
      --workforce-pool="$GCP_POOL" --location=global \
      --display-name="Keycloak programmatic (caged)" \
      --issuer-uri="$ISSUER" --client-id="$GCP_AUDIENCE" \
      --jwk-json-path="$JWKS_FILE" --attribute-mapping="$ATTR_MAPPING" \
      --web-sso-response-type=id-token \
      --web-sso-assertion-claims-behavior=only-id-token-claims
  fi
}

# ---- mint id_token via RFC 7523 JWT Authorization Grant ----
# Sign an assertion with the committed asserter key; Keycloak validates it against the
# baked publicKeySignatureVerifier and resolves ASSERTER_SUB to the federated-linked user.
mint_idtoken() {
  local z_tokurl="$KC/realms/$REALM/protocol/openid-connect/token"
  local z_iat exp jti z_header z_payload z_signing z_sig z_assertion
  z_iat=$(date +%s); exp=$((z_iat + 300)); jti="jti-${z_iat}-$$"
  z_header="{\"alg\":\"RS256\",\"typ\":\"JWT\",\"kid\":\"$ASSERTER_KID\"}"
  # aud must be the realm's FRONTEND issuer ($ISSUER, from frontendUrl), not the localhost
  # token endpoint — frontendUrl rewrites the issuer, so localhost fails "Invalid token audience".
  z_payload="{\"iss\":\"$ASSERTER_ISSUER\",\"sub\":\"$ASSERTER_SUB\",\"aud\":\"$ISSUER\",\"iat\":$z_iat,\"exp\":$exp,\"jti\":\"$jti\"}"
  z_signing="$(printf '%s' "$z_header" | b64url).$(printf '%s' "$z_payload" | b64url)"
  z_sig=$(printf '%s' "$z_signing" | openssl dgst -sha256 -sign "$ASSERTER_KEY" -binary | b64url)
  z_assertion="${z_signing}.${z_sig}"
  Z_KC_CLIENT="${KC_CLIENT}" Z_KC_CSEC="${KC_CLIENT_SECRET}" Z_ASSERTION="${z_assertion}" \
    jq -nr '"grant_type=\("urn:ietf:params:oauth:grant-type:jwt-bearer"|@uri)&client_id=\(env.Z_KC_CLIENT|@uri)&client_secret=\(env.Z_KC_CSEC|@uri)&scope=openid&assertion=\(env.Z_ASSERTION|@uri)"' \
    | curl -s "$z_tokurl" --data @- \
    | jq -r '.id_token // empty'
}

# ---- STS exchange: Keycloak id_token -> Google federated token ----
sts_exchange() {
  local z_idtok="$1"
  local z_aud="//iam.googleapis.com/locations/global/workforcePools/${GCP_POOL}/providers/${GCP_PROVIDER}"
  Z_AUD="${z_aud}" Z_IDTOK="${z_idtok}" \
    jq -nr '"grant_type=\("urn:ietf:params:oauth:grant-type:token-exchange"|@uri)&audience=\(env.Z_AUD|@uri)&scope=\("https://www.googleapis.com/auth/cloud-platform"|@uri)&requested_token_type=\("urn:ietf:params:oauth:token-type:access_token"|@uri)&subject_token_type=\("urn:ietf:params:oauth:token-type:id_token"|@uri)&subject_token=\(env.Z_IDTOK|@uri)"' \
    | curl -s -X POST "https://sts.googleapis.com/v1/token" \
        -H "Content-Type: application/x-www-form-urlencoded" \
        --data @-
}

decode_jwt() {
  printf '%s' "$1" | python3 -c "import sys,base64,json;t=sys.stdin.read().split('.')[1];t+='='*(-len(t)%4);d=json.loads(base64.urlsafe_b64decode(t));print(json.dumps({k:d.get(k) for k in ['iss','aud','sub','typ','exp']},indent=2))" 2>/dev/null || true
}
decode_sub() {
  printf '%s' "$1" | python3 -c "import sys,base64,json;t=sys.stdin.read().split('.')[1];t+='='*(-len(t)%4);print(json.loads(base64.urlsafe_b64decode(t))['sub'])"
}

# ---- Stage B: brevet (payor-direct), don, authorized AR call ----
brevet() {
  local z_principal="$1"
  export CLOUDSDK_AUTH_ACCESS_TOKEN; CLOUDSDK_AUTH_ACCESS_TOKEN=$(payor_token)
  gcloud iam service-accounts add-iam-policy-binding "$MANTLE_SA" --project="$DEPOT_PROJECT" \
    --member="$z_principal" --role="roles/iam.serviceAccountTokenCreator" --condition=None >/dev/null \
    && echo "granted tokenCreator on $MANTLE_SA"
  gcloud projects add-iam-policy-binding "$DEPOT_PROJECT" \
    --member="$z_principal" --role="roles/serviceusage.serviceUsageConsumer" --condition=None >/dev/null \
    && echo "granted serviceUsageConsumer on $DEPOT_PROJECT"
}

don() {
  local z_fed="$1" i z_tok
  for i in 1 2 3 4 5 6 7 8; do
    z_tok=$(printf 'Authorization: Bearer %s\n' "$z_fed" | curl -s -X POST \
      "https://iamcredentials.googleapis.com/v1/projects/-/serviceAccounts/${MANTLE_SA}:generateAccessToken" \
      -H @- \
      -H "x-goog-user-project: ${DEPOT_PROJECT}" \
      -H "Content-Type: application/json" \
      --data '{"scope":["https://www.googleapis.com/auth/cloud-platform"]}' \
      | jq -r '.accessToken // empty')
    [ -n "$z_tok" ] && { printf '%s' "$z_tok"; return 0; }
    echo "don attempt $i: not yet (IAM propagation) — sleeping 10s" >&2
    sleep 10
  done
  return 1
}

ar_call() {
  local z_tok="$1"
  local z_url="https://artifactregistry.googleapis.com/v1/projects/${DEPOT_PROJECT}/locations/${DEPOT_REGION}/repositories"
  printf 'Authorization: Bearer %s\n' "$z_tok" | curl -s -H @- "$z_url" \
    | jq 'if has("repositories") then {RESULT:"AUTHORIZED-AR-CALL-OK", repo_count:(.repositories|length), repos:[.repositories[].name]} else {RESULT:"FAILED", error:.error} end'
}

main() {
  # `mint` mode: local Done-when check only — boots against the baked realm and mints
  # via RFC 7523, no GCP and no admin-REST. The bare invocation runs the full chain.
  if [ "${1:-}" = "mint" ]; then
    say "LOCAL MINT CHECK — RFC 7523 against the baked realm (no GCP, no admin-REST)"
    local z_idtok; z_idtok=$(mint_idtoken)
    [ -n "$z_idtok" ] || { echo "FAILED to mint id_token via RFC 7523"; return 1; }
    decode_jwt "$z_idtok"
    echo "LOCAL_MINT_OK"
    return 0
  fi

  say "Stage A.1 — fetch signing JWKS (the twiddle: ephemeral realm key's public half)"
  fetch_jwks

  say "Stage A.2 — ensure GCP pool + programmatic provider"
  ensure_gcp_provider

  say "Stage A.3 — mint id_token via RFC 7523 JWT authorization grant"
  local z_idtok; z_idtok=$(mint_idtoken)
  [ -n "$z_idtok" ] || { echo "FAILED to mint id_token"; return 1; }
  decode_jwt "$z_idtok"

  say "Stage A.5 — STS exchange (Keycloak id_token -> Google federated token)"
  local z_sts z_fed
  z_sts=$(sts_exchange "$z_idtok")
  z_fed=$(echo "$z_sts" | jq -r '.access_token // empty')
  [ -n "$z_fed" ] || { echo "STS FAILED:"; echo "$z_sts" | jq '{error,error_description}'; return 1; }
  echo "{\"RESULT\":\"FEDERATED-TOKEN-OK\",\"fed_token_len\":${#z_fed}}"

  local z_sub z_principal
  z_sub=$(decode_sub "$z_idtok")
  z_principal="principal://iam.googleapis.com/locations/global/workforcePools/${GCP_POOL}/subject/${z_sub}"

  say "Stage B.1 — brevet (payor-direct): grant the fdkyclk subject tokenCreator on the ${MANTLE} mantle + serviceUsageConsumer"
  brevet "$z_principal"

  say "Stage B.2 — don the ${MANTLE} mantle (generateAccessToken with the federated token)"
  local z_mtok; z_mtok=$(don "$z_fed") || { echo "DON FAILED"; return 1; }
  echo "mantle token len: ${#z_mtok}"

  say "Stage B.3 — authorized depot-API call (Artifact Registry repositories.list)"
  ar_call "$z_mtok"
}

main "$@"
