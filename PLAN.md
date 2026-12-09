# The Hollow City — Construction Plan, Estimates & Compute Requirements (`PLAN.md`)

> Derived from [GDD.md](GDD.md), [SPEC.md](SPEC.md), and [AGENTS.md](AGENTS.md). This plan breaks the full construction of **The Hollow City** into concrete phases and steps, with realistic effort estimates and explicit compute resource requirements for each stage.

---

## Effort & Compute Assumptions

- **Two Estimate Columns**:
  - **Solo + AI Agents**: 1 engineer orchestrating AI coding agents + Blender MCP automation (~40 hrs/week).
  - **Small Team (3–4 devs)**: 2 Rust/Bevy engineers + 1–2 Technical Artists/Designers working in parallel.
- **Baseline Dev Workstation**: 8–16 core CPU, 32 GB RAM, NVMe SSD, 8–12 GB VRAM GPU (e.g., RTX 3060/4070 or RX 6700 XT+), with `lld`/`mold` fast linker enabled.
- **Cross-Platform Rule**: Every phase must keep `cargo test --workspace`, `cargo check --target wasm32-unknown-unknown`, and (from Phase 2 onward) `cargo check --target aarch64-linux-android` green.

---

## Visual Aesthetics & Playable Character Model Design

- **Playable Character Art Direction**: All five playable characters (**Soldier**, **Medic**, **Mage**, **Mechanic**, **Martial Artist**) must be **young, beautiful women** clad in grounded, dark tactical cyberpunk attire that harmonizes with the rain-soaked neon-noir aesthetic.
- **Canonical Reference Models (`examples/`)**: Character proportions, facial styling, hair, silhouette detail, and PBR material fidelity must closely resemble the existing reference `.glb` models in `examples/`:
  - `examples/Soldier.glb`
  - `examples/Mage.glb`
  - `examples/MartialArtist.glb`
- **Deriving Missing Class Models (Medic & Mechanic)**: There are **no pre-existing example models for the Medic or Mechanic**. During Phase 2, both models must be **derived in Blender (via Blender MCP) from `Soldier.glb`, `Mage.glb`, and `MartialArtist.glb`**—reusing their baseline female proportions, facial aesthetic, shader setup, and unified humanoid armature while customizing class-distinct gear (e.g., bio-tech harness/med-pack/visor for **Medic**; reinforced utility exo-rig/tool belt/drone pack for **Mechanic**).

---

## Phase 0 — Repository, Cargo Workspace & Cross-Platform CI Foundation

**Goal**: Establish the modular Rust/Bevy workspace, asset pipeline tooling, and automated multi-platform build verification before writing gameplay code.

### Concrete Steps
1. **Initialize Cargo Workspace**: Create root `Cargo.toml` and scaffold all 9 crates (`hollow_core`, `hollow_combat`, `hollow_classes`, `hollow_world`, `hollow_destruction`, `hollow_ai`, `hollow_quests`, `hollow_ui`, `hollow_app`) with empty Bevy `Plugin` stubs.
2. **Configure Cross-Platform Targets**:
   - Windows/Linux desktop binary entrypoint in `hollow_app`.
   - WASM/WebGPU build via `trunk` (`index.html`, `Trunk.toml`, `getrandom` `wasm_js` feature, Pointer Lock setup).
   - Android library entrypoint (`cdylib` + `cargo-apk` / `xbuild` manifest).
3. **Configure Fast Dev Builds, Test Harness & CI**: Add `.cargo/config.toml` (`lld`/`mold`), Bevy dynamic linking for dev builds, shared headless Bevy `MinimalPlugins` test utilities (`proptest`, `criterion`, `wasm-bindgen-test`), and GitHub Actions workflows for PR checks (`fmt`, `clippy`, `test`, `wasm32`, `aarch64-linux-android`) plus a scheduled nightly workflow for benchmarks and `soak_` tests.
4. **Provision Remote Linux Test Cluster**: Bootstrap the 6 LAN Linux nodes (`192.168.1.32`, `192.168.1.33`, `192.168.1.58`, `192.168.1.59`, `192.168.1.60`, `192.168.1.61`) over passwordless `root` SSH with `rust-toolchain.toml`, `mold`/`lld`, `sccache`, `wasm32-unknown-unknown`, Android NDK, and a cluster dispatcher script (`scripts/remote_test_cluster.ps1`) to shard tests, benchmarks, and soak suites into `/opt/hollow-city-ci`.
5. **Verify Blender MCP Pipeline**: Create `blender/scripts/` template scripts (scale/orientation normalization, NLA bake, glTF `.glb` export, `gltf-transform` KTX2 compression) and validate a test cube/character loads cleanly in Bevy on Desktop and WebGPU.

- **Time Estimate**: **3–5 days** (Solo + AI) | **2–3 days** (Small Team)
- **Compute Resources**:
  - *Local Dev*: 8+ CPU cores, 16–32 GB RAM, 20 GB SSD (Cargo target cache + Android NDK).
  - *Remote Linux Test Cluster*: 6 LAN nodes (`192.168.1.32`, `.33`, `.58`, `.59`, `.60`, `.61`) hosting persistent `/opt/hollow-city-ci` caches for parallel testing, cross-compilation, benchmarks, and soak runs.
  - *CI/CD*: Standard GitHub Actions runners (`ubuntu-latest`, `windows-latest`, 2–4 vCPU, 7–16 GB RAM) for public PR gating; ~15–25 min initial cold build, ~3–5 min cached.

---

## Phase 1 — Vertical Slice: Core OTS Movement, Hybrid Combat & Reference Street Block

**Goal**: Build a playable, visually representative single rain-soaked cyberpunk street block with 1 enterable immersive interior, 1 class (**Soldier**), OTS gunplay + melee, destructible cover, and the reference HUD.

### Concrete Steps
1. **Player Controller & OTS Camera (`hollow_core`, `hollow_combat`)**:
   - Implement `avian3d` kinematic character controller (walk, sprint, crouch, dodge with i-frames, vaulting) and `leafwing-input-manager` action map.
   - Build OTS spring-arm camera (left-shoulder framing, ADS forward dolly, shoulder swap, wall collision).
2. **Hybrid Gunplay & Melee (`hollow_combat`)**:
   - Implement `.ron`-driven weapon definitions (starting with `RAVEN-9` assault rifle + tactical knife).
   - Add ballistic raycast/projectile firing, tracers, recoil/bloom, reload, fire-mode switching, 3-hit melee combo, heavy attack, parry, and shoot-to-melee cancel windows.
3. **Blender MCP Vertical-Slice Assets (`blender/`, `assets/`)**:
   - Model, rig (unified humanoid skeleton), and animate the playable **Soldier** protagonist (matching the young female visual style and proportions of `examples/Soldier.glb`, with idle/aim, walk/aim, sprint, reload, melee combo, dodge animations) and `RAVEN-9` rifle via Blender MCP.
   - Model 1 modular wet-asphalt street block, original bilingual neon signs, street cover, and 1 seamlessly enterable storefront interior.
4. **Cyberpunk Atmosphere & HUD (`hollow_ui`, `hollow_app`)**:
   - Implement dark night lighting, wet-asphalt low-roughness PBR reflections, volumetric/height fog, bloom, rain particles, and `bevy_kira_audio` synth + rain loop (with indoor low-pass muffling).
   - Build the 4-corner + center glowing red-orange reticle HUD matching the reference media.
5. **Basic Destructible Cover (`hollow_destruction`)**:
   - Export intact + Cell-Fractured concrete barrier & glass storefront `.glb` pairs; implement HP, damage stages, mesh swap, and capped debris ring buffer.
6. **Phase 1 Verification**: Add unit tests for weapon/recoil math and headless ECS integration tests for gunplay/melee cancel windows and debris ring-buffer cap enforcement.

- **Time Estimate**: **3–4 weeks** (Solo + AI) | **2 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev*: 8–16 CPU cores, 32 GB RAM, **8+ GB VRAM GPU** (for Bevy PBR/bloom/fog testing + Blender viewport/Cycles texture baking).
  - *Blender MCP*: GPU acceleration (CUDA/OptiX/HIP) strongly recommended for baking AO/normal maps and Cell Fracture simulations (~1–2 min per hero asset).
  - *WebGPU Verification*: Local `trunk serve` + Chrome/Edge WebGPU testing (minimal extra compute).

---

## Phase 2 — All 5 Character Classes, XP & Per-Level Ability Upgrades

**Goal**: Implement the full class roster (**Soldier**, **Medic**, **Mage**, **Mechanic**, **Martial Artist**) and the XP progression loop where players upgrade an ability at every level.

### Concrete Steps
1. **Progression Engine (`hollow_classes`)**:
   - Data-driven `.ron` XP curve (Levels 1–30), XP award events, level-up notifications, and `+1 Ability Upgrade Point` per level.
   - Implement 5-rank ability scaling and Rank 3 / Rank 5 branching specialization modifiers.
2. **Implement All 5 Class Kits (`hollow_classes`, `hollow_combat`)**:
   - Build all 20 Active Abilities (4 per class) and 15 Passives (3 per class), including deployables (Mechanic turrets/drones), AoE fields (Medic nanite field, Mage gravity well), and Martial Artist deflect/dash-strike.
3. **Class Visuals, Weapons & Animations (Blender MCP)**:
   - Align **Soldier**, **Mage**, and **Martial Artist** playable models with `examples/Soldier.glb`, `examples/Mage.glb`, and `examples/MartialArtist.glb` (all young, beautiful women on the shared humanoid rig, normalized for scale, orientation, LODs, and KTX2 textures).
   - **Derive Medic & Mechanic models** (which have no pre-existing files in `examples/`) from `Soldier.glb`, `Mage.glb`, and `MartialArtist.glb` as stylistic/proportional templates, adding class-distinct bio-tech (**Medic**) and engineering/drone (**Mechanic**) tactical gear.
   - Author signature weapons (SMG, conduit/rail-pistol, shotgun/wrench, cyber-blades/tonfas) and ability cast animations on the shared humanoid rig.
4. **Skill Upgrade UI, Tests & Android Controls (`hollow_ui`, `hollow_app`)**:
   - Build the class selection screen and per-level ability upgrade UI.
   - Add `proptest` invariants verifying "+1 Ability Upgrade Point every level" across Levels 1–30 and headless integration tests for all 5 class kits.
   - Implement Android virtual touch sticks/buttons + Bluetooth gamepad mapping and verify first full APK build on an Android device/emulator.

- **Time Estimate**: **4–5 weeks** (Solo + AI) | **2.5–3 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev*: 16 CPU cores, 32 GB RAM, 8–12 GB VRAM GPU.
  - *Android Build & Test*: +15 GB SSD for Android SDK/NDK/emulator images; 1 physical mid-range Android test device (Snapdragon 7/8-series or Tensor with Vulkan) recommended over slow CPU emulation.

---

## Phase 3 — Enemy AI, NavMesh & Squad-Leading Bosses

**Goal**: Deliver tactical enemy factions and the signature **Bosses that command squads of smaller enemies**, fully reactive to destructible cover.

### Concrete Steps
1. **NavMesh & Runtime Destruction Updates (`hollow_ai`)**:
   - Integrate `oxidized_navigation` with `avian3d` colliders; trigger incremental async NavMesh tile rebuilds when Tier 2/3 cover or interior walls are destroyed.
2. **Enemy Archetypes (`hollow_ai`)**:
   - Implement Troopers (cover-seeking, suppression), Rushers (flanking melee), Snipers/Techs (laser telegraphs, drones), and Heavies (armor plating + weak points) driven by `.ron` behavior configs.
3. **Boss Squad-Command System (`hollow_ai`)**:
   - Build `BossSquadController` with tactical orders (*Focus Fire*, *Flank*, *Shield Wall*, *Call Reinforcements*), command aura buffs on nearby minions, visual tether/command telegraphs, and lieutenant-kill counterplay.
4. **Enemy & Boss 3D Assets & Benchmarks (Blender MCP, `benches/`)**:
   - Model, rig, and animate 4 base enemy silhouettes + 3 distinct squad-leading Bosses using the shared humanoid armature (plus 1 mech/heavy rig).
   - Add `criterion` benchmarks for NavMesh tile rebuild latency (`< 4 ms`) and 50-enemy + Boss squad-command tick cost (`< 2 ms`), plus headless integration tests for Boss orders and lieutenant buff stripping.

- **Time Estimate**: **3–4 weeks** (Solo + AI) | **2 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev*: 8–16 CPU cores, 32 GB RAM (NavMesh tile generation + AI stress-testing with 30+ simultaneous entities).
  - *Blender MCP*: 8–12 GB VRAM GPU for boss high-poly sculpting/retopology and normal/ORM texture baking.

---

## Phase 4 — Single Seamless City & Immersive Interiors Streaming

**Goal**: Scale from 1 street block to the full interconnected 5-district city where nearly every building is seamlessly enterable without loading screens.

### Concrete Steps
1. **World Partition & Streaming (`hollow_world`)**:
   - Implement `64m x 64m` chunk streaming around the player, async `.glb` scene loading via `AssetServer`, and automatic unloading of distant chunks.
   - Implement doorway portal/frustum culling for interiors so interior props and lights only draw when visible or nearby.
2. **Modular City & Interior Kits (Blender MCP)**:
   - Author reusable modular exterior facades, wet streets, skybridges, neon signage kits (original IP), and 15–20 mix-and-match interior room modules (hotel rooms, shops, bars, clinics, offices, apartments, stairwells) with LOD0–LOD2 and pre-fractured interior partitions.
3. **Assemble the 5 Districts (`hollow_world`, `assets/maps/`)**:
   - Construct **Neon Core**, **Corporate Spires**, **Industrial Undercity**, **The Warrens**, and **Sunken Transit** with seamless street, rooftop, and transit connections.
4. **Minimap, Telemetry & Streaming Soak Test (`hollow_ui`, `hollow_world`)**:
   - Wire top-right circular radar minimap (`RenderTarget` or vector road-graph shader) with live player chevron, enemy/POI blips, district name, and 24-hour clock.
   - Add `soak_city_chunk_streaming` (accelerated headless bot traversing all 5 districts) verifying zero leaked entities, colliders, or unbounded memory growth.

- **Time Estimate**: **5–7 weeks** (Solo + AI) | **3–4 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev & Blender*: **16+ CPU cores, 32–64 GB RAM, 12–16 GB VRAM GPU**, 50–100 GB NVMe SSD (large multi-building `.blend` assemblies, batch LOD decimation, batch KTX2 texture compression, and city-wide streaming profiling).
  - *Optional Batch Asset Processing*: Can offload KTX2 texture compression and LOD baking to a multi-core cloud/CI runner (e.g., 16 vCPU spot instance for a few hours) if local CPU is limited.

---

## Phase 5 — Quests, NPCs, Dialogue & In-World Vendor Economy

**Goal**: Populate the immersive interiors and streets with the Main Quest, Side Quests, dialogue, loot, and physical vendors.

### Concrete Steps
1. **Quest & Objective Engine (`hollow_quests`)**:
   - Build `.ron`-driven quest state machine (objectives, prerequisites, triggers, branching outcomes, XP/Credit/item rewards) wired to the bottom-right HUD objective tracker.
2. **In-World Vendors & Inventory (`hollow_quests`, `hollow_ui`)**:
   - Implement vendor NPCs inside immersive interiors (Weapon Smith, Cyber-Medic, Scrap Mechanic, Black Market) with buy/sell, weapon mods, consumables, and district-reputation stock tiers.
   - Build inventory, equipment loadout, and vendor trade UI screens.
3. **Narrative Content & NPCs (`assets/data/`, Blender MCP)**:
   - Author the 5-Act Main Quest graph, 20+ Side Quests, NPC dialogue trees, and 6–8 modular civilian/vendor NPC models & idle animations.
4. **Save/Load Persistence & Schema Tests (`hollow_core`)**:
   - Serialize player class, level, XP, ability ranks, inventory, Credits, quest states, and world discovery across Desktop, Android, and WASM (`IndexedDB`).
   - Add `wasm-bindgen-test` browser tests for WASM persistence and automated `.ron` schema validation tests covering all quests, dialogue trees, and vendor tables.

- **Time Estimate**: **3–4 weeks** (Solo + AI) | **2–2.5 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev*: Standard dev workstation (8+ cores, 16–32 GB RAM, 8 GB VRAM GPU). Lightest compute phase overall.

---

## Phase 6 — Instanced Dungeon Buildings & Major Boss Encounters

**Goal**: Implement the dedicated **Dungeon** buildings (the sole exception to seamless interiors) with instanced multi-stage encounters, puzzles, and culminating squad-leading Boss arenas.

### Concrete Steps
1. **Dungeon Transition Architecture (`hollow_world`)**:
   - Build distinct architectural airlock/elevator thresholds in the city; interacting cleanly unloads exterior city chunks, plays a brief diegetic transition, and loads the instanced Dungeon scene (preserving player state and returning cleanly to the street on exit).
2. **Construct 3–5 Signature Dungeons (Blender MCP + `assets/maps/`)**:
   - Build bespoke multi-room gauntlets (e.g., *Syndicate Data Hub*, *Bio-Foundry Core*, *Apex Tower Vault*) with security doors, destructible arena cover, environmental hazards, and finale Boss chambers.
3. **Dungeon Bosses, Endgame Encounters & Transition Soak (`hollow_ai`, `hollow_quests`, `hollow_world`)**:
   - Implement multi-phase Dungeon Bosses that coordinate elite squads, summon reinforcements, and drop high-tier gear, tying directly into the Main Quest climax.
   - Add `soak_dungeon_transitions` (100+ repeated city-to-Dungeon enter/exit cycles) asserting clean scene teardown and zero orphaned entities.

- **Time Estimate**: **4–5 weeks** (Solo + AI) | **2.5–3 weeks** (Small Team)
- **Compute Resources**:
  - *Local Dev & Blender*: 16 CPU cores, 32 GB RAM, 12 GB VRAM GPU (lighting/shadow profiling for dense enclosed arenas and multi-phase VFX).

---

## Phase 7 — Cross-Platform Optimization, Quality Tiers & Release Packaging

**Goal**: Hit target frame rates and memory budgets across **Windows**, **Linux**, **Android**, and **WebAssembly / WebGPU**, polish audio/game-feel, and ship release artifacts.

### Concrete Steps
1. **WebGPU & WASM Optimization**:
   - Audit WGSL shaders against strict WebGPU binding/uniform limits; verify KTX2 Basis Universal texture compression, `wasm-opt -Oz` binary shrinking, and progressive HTTP chunk streaming so initial load stays under ~30–50 MB.
2. **Android Optimization & Input Polish**:
   - Tune Medium/Low quality tiers (1-cascade shadows, 40-chunk debris cap, scaled resolution), verify thermal throttling stability over 30-minute sessions, and refine touch HUD ergonomics.
3. **Automated Performance Suite, Rendered Soak Tests & QA**:
   - Run the scripted `--benchmark` flythrough + destruction stress scene across Desktop (1440p), WebGPU (1080p), and Android (1080p scaled) to verify P50/P95/P99 frame-time, draw-call, and VRAM budgets.
   - Execute full multi-platform rendered soak tests (2–4h Desktop, 1–2h WebGPU browser tab, 60m Android thermal/memory session) alongside the nightly accelerated headless soak suite (`soak_*`).
   - Full playtest of all 5 classes from Level 1–30, all Main/Side quests, destructible edge cases (ensuring zero soft-locks), and save/load migration tests.
4. **Release Automation (CI/CD)**:
   - Automated release pipeline building Windows `.exe`/installer, Linux AppImage/tarball, signed Android `.apk`/`.aab`, and static WebAssembly/WebGPU web bundle.

- **Time Estimate**: **3–4 weeks** (Solo + AI) | **2–3 weeks** (Small Team)
- **Compute Resources**:
  - *Local & Test Fleet*: Desktop Windows/Linux GPU rig, mid-range Android phone, and WebGPU-capable browsers (Chrome/Edge/Firefox) across multiple GPUs (NVIDIA/AMD/Intel/Apple Silicon if available).
  - *CI/CD*: Larger GitHub Actions runners (4–8 vCPU, 16–32 GB RAM) for parallel release builds (Windows + Linux + Android NDK + WASM `wasm-opt`); ~45–90 CI minutes per full release tag.

---

## Summary Rollup: Timeline & Compute Budget

| Phase | Scope | Solo + AI Estimate | Small Team (3–4) Estimate | Peak Compute Needs |
| :--- | :--- | :--- | :--- | :--- |
| **Phase 0** | Workspace, CI & Blender MCP setup | 3–5 days | 2–3 days | 8c / 16–32 GB RAM / CI runners |
| **Phase 1** | Vertical slice (street, 1 interior, Soldier, HUD) | 3–4 weeks | 2 weeks | 8–16c / 32 GB RAM / 8+ GB VRAM |
| **Phase 2** | All 5 classes, XP/per-level upgrades, Android APK | 4–5 weeks | 2.5–3 weeks | 16c / 32 GB RAM / 8–12 GB VRAM + Android device |
| **Phase 3** | Enemy AI, dynamic NavMesh, squad-leading Bosses | 3–4 weeks | 2 weeks | 16c / 32 GB RAM / 8–12 GB VRAM |
| **Phase 4** | 5-district seamless city & immersive interiors | 5–7 weeks | 3–4 weeks | **16+c / 32–64 GB RAM / 12–16 GB VRAM** (Peak) |
| **Phase 5** | Main/side quests, vendors, dialogue, save/load | 3–4 weeks | 2–2.5 weeks | 8c / 16–32 GB RAM / 8 GB VRAM |
| **Phase 6** | Instanced Dungeon buildings & finale Bosses | 4–5 weeks | 2.5–3 weeks | 16c / 32 GB RAM / 12 GB VRAM |
| **Phase 7** | Cross-platform optimization, QA & release builds | 3–4 weeks | 2–3 weeks | Multi-platform test fleet + 4–8 vCPU CI |
| **Total** | **Full Multi-Platform Release** | **~6.5 – 8.5 months** | **~4 – 5 months** | **1 strong workstation + CI + Android test device** |

### Compute & Infrastructure Cost Profile (No Heavy Cloud Required)
- **No GPU Training / ML Cloud Needed**: Because 3D assets are generated via Blender MCP locally and the game is a single-player/offline-capable action-RPG (no dedicated multiplayer server fleet), **nearly all compute is local workstation + standard CI**.
- **Recommended Hardware**: 1 primary workstation (16-core CPU, 32–64 GB RAM, 12–16 GB VRAM GPU, 1 TB NVMe SSD) + 1 mid-range Android test phone.
- **CI/CD & Distributed Test Cluster Compute**:
  - *Owned 6-Node LAN Linux Test Cluster (`192.168.1.32`, `.33`, `.58`, `.59`, `.60`, `.61`)*: Offloads sharded unit/integration tests (`.32`, `.33`), WASM/Android cross-compilation (`.58`), isolated `criterion` microbenchmarks (`.59`), and parallel multi-hour headless soak suites (`.60`, `.61`) via passwordless `root` SSH—eliminating paid cloud runner bottlenecks for heavy verification.
  - *PR Checks (GitHub Actions)*: Standard free-tier runners (`ubuntu-latest`, `windows-latest`) for lightweight PR gating (`fmt`, `clippy`, core `cargo test`, `wasm32` check).
  - *Rendered Performance & Soak Tests*: Run locally on the dev workstation GPU, WebGPU browser, and physical Android test device prior to milestone/release sign-off (avoids costly cloud GPU instances).
  - *Estimated Cloud/CI Spend*: ~$0–$20/month (most heavy compute stays on the local workstation + 6-node LAN Linux cluster), plus free-tier static CDN hosting (Cloudflare Pages / GitHub Pages) for the WebAssembly/WebGPU build.
