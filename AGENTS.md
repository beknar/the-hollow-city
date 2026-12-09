# AGENTS.md — Operational Guide for AI Agents

This file defines the architecture rules, coding standards, Blender MCP asset workflows, and cross-platform guardrails for AI agents contributing to **The Hollow City**. Read [SPEC.md](SPEC.md) for the complete game design and technical specification.

---

## 1. Project Snapshot

- **Game**: *The Hollow City* — Over-the-shoulder third-person cyberpunk action-RPG shooter with hybrid gunplay and melee combat in a single seamless dystopian city.
- **Language & Engine**: **Rust** + **Bevy** (ECS, `wgpu` renderer).
- **Target Platforms**: **Windows**, **Linux**, **Android**, and **WebAssembly / WebGPU (`wasm32-unknown-unknown`)**.
- **3D Asset Pipeline**: All 3D models, rigs, and animations are created in **Blender** using the **Blender MCP server** and exported to **glTF 2.0 (`.glb`)**.

---

## 2. Repository Layout Conventions

Keep gameplay systems modular using a Cargo workspace:
- `crates/hollow_core`: Shared components, state enums (`GameState`), math helpers, save/load data structures.
- `crates/hollow_combat`: Gunplay, melee combos, hitbox/hurtbox resolution, recoil, ADS camera offsets.
- `crates/hollow_classes`: The 5 playable classes (`Soldier`, `Medic`, `Mage`, `Mechanic`, `MartialArtist`), XP curve, per-level ability upgrade definitions.
- `crates/hollow_world`: Single-city district streaming, seamless **immersive interiors** (portal/occlusion culling), and **Dungeon** building transition gates.
- `crates/hollow_destruction`: Destructible entity HP, damage stages, intact-to-fractured mesh swapping, pooled debris physics.
- `crates/hollow_ai`: Enemy state machines/BT, cover tactics, and **Boss squad-command** coordination.
- `crates/hollow_quests`: Main quest, side quests, objective tracking, NPC dialogue, and in-world vendor economy.
- `crates/hollow_ui`: Cyberpunk HUD (top-left vitals, top-right minimap, bottom-left ammo, bottom-right weapon/objective, center glowing reticle), skill trees, menus.
- `crates/hollow_app`: Binary/library entrypoints for Desktop, Android, and WebAssembly/WebGPU.
- `assets/`: Runtime game assets (`.glb`, textures, shaders, audio, `.ron` data files).
- `blender/`: Source `.blend` files and automation scripts driven via Blender MCP.

---

## 3. Rust & Bevy Coding Standards

### ECS & Architecture
- **Plugin Isolation**: Every crate exposes a top-level Bevy `Plugin` that registers its own components, resources, events, and systems in explicit `SystemSet`s.
- **Data-Driven Design**: Define class abilities, weapon stats, enemy squads, quests, and vendor inventories in serializable `.ron` / `.json` files under `assets/data/`, not hardcoded in Rust systems.
- **Deterministic Simulation**: Run physics, combat hit-detection, cooldowns, and AI ticks in `FixedUpdate`; keep rendering, camera smoothing, and HUD updates in `Update`.
- **No Unbounded Debris**: Destructible fragments must use a capped ring-buffer/pool with TTL despawn so destruction never degrades frame rate on Android or WebGPU.

### Strict Cross-Platform Guardrails (Windows / Linux / Android / WASM+WebGPU)
Agents **must** ensure all code compiles and runs cleanly across all four targets:
1. **No Blocking I/O in Runtime Systems**: Never use `std::fs` directly in gameplay systems. Always load assets through Bevy's `AssetServer` so HTTP streaming works on WASM and APK bundling works on Android.
2. **Time & Randomness**: Always use Bevy's `Time` resource (never `std::time::Instant::now()` directly, which panics on `wasm32-unknown-unknown`). Use `rand` with WASM-compatible features (`getrandom` with `wasm_js` where needed).
3. **Threading**: Do not spawn raw OS threads (`std::thread::spawn`) in shared crates; use Bevy's `AsyncComputeTaskPool` / `IoTaskPool` which gracefully degrade on single-threaded WASM.
4. **WebGPU & Mobile Shader Limits**:
   - Keep custom WGSL shaders compliant with WebGPU limits (uniform buffer alignment, max bindings per group, no desktop-only push constants without fallbacks).
   - Provide quality tier settings (`High` for Desktop, `Medium/Low` for Android & WebGPU) controlling shadow cascades, rain particle counts, wet-surface reflection resolution, and debris limits.
5. **Input Abstraction**: Never bind gameplay logic directly to raw `KeyCode` or `MouseButton`. Route all controls through an action-mapping layer supporting Keyboard+Mouse, Gamepad, and Android Touch UI.

---

## 4. Blender MCP 3D Asset Standards

When using the **Blender MCP server** to model, rig, or animate assets:

### Geometry, Scale & Orientation
- **Units**: Metric, `1 Blender Unit = 1 Meter`. Apply all transforms (`Ctrl+A` / `bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)`) before export.
- **Origin & Orientation**: Place character/prop origins at the bottom-center ground contact point. Orient forward along `-Y` in Blender so glTF 2.0 exports cleanly to Bevy (`-Z` forward, `+Y` up).
- **Clean Topology**: Manifold geometry, consistent outward normals, quad-dominant mesh for deformable characters, triangulated on glTF export.

### Rigging & Animation
- **Armatures**: Use a consistent humanoid bone naming convention (`root`, `pelvis`, `spine_01`, `spine_02`, `chest`, `neck`, `head`, `shoulder_L/R`, `upper_arm_L/R`, `lower_arm_L/R`, `hand_L/R`, `weapon_socket_R`, `thigh_L/R`, `shin_L/R`, `foot_L/R`).
- **Animation Clips**: Bake and push every animation to a named **NLA Track** before exporting. Avoid relying on Blender-only drivers or constraints that do not bake cleanly into glTF.

### Materials, Visual Fidelity & IP Safety
- **PBR Setup**: Use **Principled BSDF** only. Drive wet/cyberpunk sheen via Roughness and Metallic maps, and neon accents via Emissive sockets.
- **Texture Budgets**: Max `2048x2048` for hero characters/weapons, `1024x1024` for modular architecture/props, `512x512` for small clutter (compressed/downscaled automatically for Android/WASM builds).
- **Original Signage Only**: Match the moody, neon-lit, bilingual cyberpunk aesthetic from the reference media, but **never** embed real-world trademarks or third-party game IP (e.g., do not use "Kiroshi" or copyrighted logos).

### Destructible & Interior Assets
- **Immersive Interiors**: Model buildings as modular exterior + interior shells with clean doorway portals so players can walk straight inside without loading screens.
- **Dungeon Entrances**: Clearly mark Dungeon buildings with distinct architectural thresholds/airlocks that trigger instanced level transitions.
- **Destructibles**: Export both `<asset>_intact.glb` and `<asset>_fractured.glb` (generated via Blender Cell Fracture) with matching pivot points and low-poly collision shapes.

---

## 5. Build & Verification Commands

Run these checks before marking any implementation task complete (adjust crate/package names once workspace is initialized):

```powershell
# Format & Lint
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Unit & Integration Tests
cargo test --workspace

# Verify WebAssembly / WebGPU compilation
cargo check --target wasm32-unknown-unknown -p hollow_app

# Verify Android compilation (when Android NDK/targets are configured)
cargo check --target aarch64-linux-android -p hollow_app
```

---

## 6. Agent Workflow & Definition of Done

1. **Read First**: Check [SPEC.md](SPEC.md) before designing new systems or assets so class identities, HUD layout, and world rules stay consistent.
2. **Small, Testable Increments**: Prefer vertical, runnable slices over massive unverified refactors.
3. **Verify Assets In-Engine**: After generating or modifying a `.glb` via Blender MCP, confirm it loads without glTF warnings, has correct scale/orientation, and plays its expected animations.
4. **Never Break Cross-Platform Builds**: Every PR/change touching shared crates must pass `cargo test` and `cargo check --target wasm32-unknown-unknown`.
5. **Update Docs**: When adding new crates, data schemas, or Blender MCP scripts, update `SPEC.md` or `AGENTS.md` to reflect reality.
