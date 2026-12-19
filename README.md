# Pioneer (`/program-maker`)

**Pure Rust Security-First 9-Stage Software Engineering Skill Suite for Antigravity (Gemini), Claude Code, and GPT / Codex**

Pioneer enforces a strict **Security-First + Pure Rust Reconstruction + Adversarial Red-Team Gate** workflow across every stage of building software. Even when referencing non-Rust prototypes or libraries, Pioneer reconstructs the system in **Pure Rust** and blocks stage progression until adversarial hacker checks pass with zero findings.

---

## 1. Skill Suite Architecture (1 Main + 9 Stage Skills)

| Order | Skill Command | Responsibility | Integrated Open-Source Security Standard |
| :---: | :--- | :--- | :--- |
| **Main** | `/program-maker` | Root orchestrator; auto-enables `/grill-me` (with explicit recommendation reasons) + `/goal` end-to-end completion | All 4 standards + Pure Rust `pioneer-sec-audit` |
| **Stage 1** | `/program-1st-personal` | Secret isolation (`.env`), `.gitignore`, 60s single-use HMAC dual-gate, anti-bulk-scraping (`404` stealth + rate-limit), binary `strip = true` | `gitleaks/gitleaks`, `EmbarkStudios/cargo-deny` |
| **Stage 2** | `/program-2nd-database` | Pure Rust typed DB schema (`rusqlite`/`sqlx`), AEAD field encryption, `Argon2id`, read-only vs read-write pool separation, `owner_id` columns | `OWASP/ASVS` (V6, V12) |
| **Stage 3** | `/program-3rd-backend` | Pure Rust functional reconstruction, parameterized SQL bindings, anti-IDOR signatures, transaction race-condition locks, zero-leak errors | `OWASP/ASVS` (V1, V4, V5), `rustsec/rustsec` |
| **Stage 4** | `/program-4th-frontend` | Pre-design Frontend-Backend binding, minimal DTO projection, `HttpOnly/SameSite=Strict`, strict CORS/CSRF, zero secrets in WASM/bundles | `OWASP/ASVS` (V3, V13, V14) |
| **Stage 5** | `/program-5th-uiux` | `/unslop` visual craft + UI security (`CSP`, XSS escaping, `X-Frame-Options: DENY`, magic-byte upload sanitization, anti-enumeration timing) | `OWASP/ASVS` (V5, V14) |
| **Stage 6** | `/program-6th-mcp` | Unified Pure Rust CLI + `stdio` MCP server for Claude, Gemini, and GPT; `canonicalize` path sandbox, `Origin` check, human approval tokens | `slowmist/MCP-Security-Checklist`, `OWASP LLM Top 10` |
| **Stage 7** | `/program-7th-security` | Local sandbox (`127.0.0.1` + ephemeral test DB) adversarial hacker red-team penetration suite (`tests/redteam_security.rs`) | Full 6-scenario red-team battery |
| **Stage 8** | `/program-8th-github` | Full git commit history secret scan + explicit human approval gate for repository URL, spelling, visibility (`Public`/`Private`), and CI | `gitleaks/gitleaks` + GitHub Actions CI |
| **Stage 9** | `/program-9th-update` | Deterministic post-release stage re-entry routing guide (`UPGRADE_ROUTING_GUIDE.md`) and non-destructive `V.major.minor.patch` archiving | Regression gate matrix |

---

## 2. Quick Installation (Windows PowerShell & macOS/Linux)

```powershell
git clone https://github.com/nators-app/pioneer.git
cd pioneer
powershell -ExecutionPolicy Bypass -File .\install.ps1
```

```bash
git clone https://github.com/nators-app/pioneer.git
cd pioneer
bash ./install.sh
```

Single-file web chat bundle (ChatGPT Web / Claude Web / Gemini Web): upload [`PROGRAM_MAKER_ALL_IN_ONE.md`](./PROGRAM_MAKER_ALL_IN_ONE.md).

---

## 3. Built-in Zero-Dependency Pure Rust Scanner & MCP Server (`scanner/`)

`pioneer-sec-audit` compiles with standard `rustc`/`cargo` using **zero external crate dependencies** (zero supply-chain exposure):

```bash
cd scanner
cargo test
cargo build --release

# Scan a project directory and its full git commit history
./target/release/pioneer-sec-audit scan .. --git-history

# Run as a sandboxed read-only stdio MCP server for Claude / Gemini / Codex
./target/release/pioneer-sec-audit mcp --stdio --root ..
```

## License

Released under the [MIT License](./LICENSE).
