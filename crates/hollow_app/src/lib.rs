use bevy::prelude::*;
use hollow_ai::HollowAiPlugin;
use hollow_classes::HollowClassesPlugin;
use hollow_combat::HollowCombatPlugin;
use hollow_core::HollowCorePlugin;
use hollow_destruction::HollowDestructionPlugin;
use hollow_quests::HollowQuestsPlugin;
use hollow_ui::HollowUiPlugin;
use hollow_world::HollowWorldPlugin;

/// Registers all gameplay domain plugins onto the provided Bevy `App`.
pub fn add_game_plugins(app: &mut App) -> &mut App {
    app.add_plugins((
        HollowCorePlugin,
        HollowCombatPlugin,
        HollowClassesPlugin,
        HollowWorldPlugin,
        HollowDestructionPlugin,
        HollowAiPlugin,
        HollowQuestsPlugin,
        HollowUiPlugin,
    ))
}

/// Builds the full cross-platform Bevy `App` for Desktop, Android, and WebAssembly/WebGPU.
pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "The Hollow City".into(),
            canvas: Some("#hollow-canvas".into()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    }));
    add_game_plugins(&mut app);
    app
}

/// Main entrypoint shared by Desktop and WebAssembly binaries.
pub fn run() {
    build_app().run();
}

#[cfg(target_os = "android")]
#[bevy_main]
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use hollow_core::GameState;

    #[test]
    fn all_domain_plugins_compose_cleanly_headlessly() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin));
        add_game_plugins(&mut app);
        app.update();

        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Boot
        );
    }
}
