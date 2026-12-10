# XblPresenceSet-larp-presence-integration

Staging **non invasivo** per emulare **Rich Presence** (contratto XblPresence osservato) dentro `larp` su Windows 11. Fornisce un bridge locale (JSON + log) pensato per integrazione con un bridge Discord locale, senza dipendenze da servizi Xbox Live.

> Stato: **staging / reference implementation**. Nessuna modifica viene applicata al sorgente `larp` finché non esegui manualmente lo script di apply.

## Biografia del progetto
**XblPresenceSet-larp-presence-integration** nasce dall’analisi del comportamento di presence osservato (XblPresence) con l’obiettivo di replicarlo in ambiente locale su Windows 11, in modo sicuro e verificabile. Il progetto fa parte del lavoro di ricerca/sperimentazione di **Take Tree Organization** su tooling, emulazione e integrazione locale: l’approccio è evidence-first (log reali, nessuna missione/stato inventato) e privacy-first (nessun dato in uscita dal PC).

- Autore: **ByteStalker00 (hybrid2391 / Take Tree Organization)**
- Organizzazione: https://github.com/Take-Tree-Organization
- Licenza: MIT

## Obiettivo
- Replicare il comportamento presence (stati reali dal gioco/larp) per un bridge locale Windows/Discord.
- Esporre uno stato leggibile localmente (`presence_state.json`) e un log diagnostico (`presence_bridge.log`).

## Fuori scope (esplicito)
- Nessun servizio/account/rete Microsoft o Xbox Live (no login, no cloud, no social).
- Nessuna comunicazione esterna: solo file locali + IPC locale Discord.
- Nessuna modifica automatica al sorgente `larp`.

## Evidenza (da documentazione/decompilati)
- `XblPresenceSetPresenceAsync` / `XblPresenceGetPresenceAsync`
- endpoint `userpresence`: `/users/xuid(...)/devices/current/titles/current`
- categoria servizio `RichPresence`
- payload con `state` + `activity.richPresence{ id, scid, params }`

## Contenuto del repository
- `impl/` — sorgenti staged da copiare nel source larp (quando vuoi)
  - `impl/crates/larp-hle/src/modules/presence.rs` (modulo presence, nuovo)
  - `impl/crates/larp-hle/src/modules/mod.rs` (registrazione modulo)
  - `impl/crates/larp-hle/src/modules/xgameruntime.rs` (hook staging)
  - `impl/NOTES.txt`
- `patch/` — snapshot originali larp (riferimento read-only)
  - `patch/manifest.json` + snapshot `.rs`
- `scripts/` — check/snapshot/apply/copy/run
  - `check_presence_hooks.ps1` — verifica read-only se gli hook presence esistono in `D:\...\larp-1.3.0`
  - `snapshot_larp_presence_points.ps1` — ricrea snapshot da sorgente larp a `patch/`
  - `apply_to_d_larp_source.ps1` — **APPLICA** i file staged nel sorgente larp (solo manuale)
  - `copy_notes_to_gtavi_presence.ps1`, `run_larp_with_presence_log.ps1`
- `WARN.md` — avvertenze di sicurezza/uso
- `LICENSE` — MIT

## Contratto JSON (bridge locale)
Campi scritti/attesi:
`source, service, endpoint, presence_state, details, state, rich_presence_id, scid, updated_at, raw_calls, last_source`

File locali (default, sovrascrivibili via env):
- `%LOCALAPPDATA%\Larp\presence\presence_state.json` (`LARP_PRESENCE_STATE_FILE`)
- `%LOCALAPPDATA%\Larp\presence\presence_bridge.log` (`LARP_PRESENCE_LOG_FILE`)

## Integrazione (manuale, dopo review)
1. `powershell -ExecutionPolicy Bypass -File .\scripts\snapshot_larp_presence_points.ps1`
2. Verifica `impl/` e compila `larp` (target Windows).
3. `powershell -ExecutionPolicy Bypass -File .\scripts\apply_to_d_larp_source.ps1`
4. Avvia larp con logging dettagliato e controlla:
   - `%LOCALAPPDATA%\Larp\presence\presence_bridge.log`
   - `%LOCALAPPDATA%\Larp\presence\presence_state.json`

## Avvertenze (importante)
- Non usare servizi/account/rete Microsoft/Xbox Live per questo bridge: obiettivo = emulazione locale del comportamento presence osservato.
- Non modificare automaticamente il sorgente in `D:\Users\hybrid2391\Tools\larp-1.3.0`: usare `apply_to_d_larp_source.ps1` solo dopo review.
- Nessun dato deve uscire dal PC: solo file JSON/log locali + IPC locale Discord.
- I log possono contenere ID/SCID/parametri presence: trattarli come diagnostica locale.
- Prima di mappare “missione/stato giocatore” serve evidenza da log reali (nessuna guess).

## Note per miglioramenti / feedback
Suggerimenti e segnalazioni sono benvenuti tramite **Issues** (note/consigli). Le modifiche al codice sono gestite dai maintainer dell’organizzazione.

## Licenza
MIT — vedi [`LICENSE`](./LICENSE). Copyright (c) 2026 ByteStalker00.
