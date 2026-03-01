use avian2d::prelude::*;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::input::common_conditions::input_toggle_active;
use bevy::prelude::*;
use bevy_ecs_tiled::debug::TiledDebugPluginGroup;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;

pub struct DevToolsPlugin;

impl Plugin for DevToolsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PhysicsDebugPlugin)
            .add_plugins(TiledDebugPluginGroup)
            .add_plugins(EguiPlugin::default())
            .add_plugins(
                WorldInspectorPlugin::default()
                    .run_if(input_toggle_active(false, KeyCode::Escape)),
            )
            .add_plugins(FrameTimeDiagnosticsPlugin { ..default() });
    }
}
