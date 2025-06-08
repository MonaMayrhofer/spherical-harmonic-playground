use bevy::app::Plugin;
use bevy::ecs::system::SystemState;
use bevy::{
    prelude::*,
    render::camera::Viewport,
    window::{PrimaryWindow, Window},
};
use bevy_egui::egui::text::LayoutJob;
use bevy_egui::egui::{Align, DragValue, FontId, TextEdit, TextFormat, Widget};
use bevy_egui::{EguiContext, EguiContextPass, EguiContextSettings, EguiUserTextures, egui};

use egui_dock::{DockArea, DockState, NodeIndex, Style};

use crate::sph_plugin::sph_baking::BakedSphericalHarmonic;
use crate::sph_plugin::spherical_harmonic::SphericalHarmonicParameters;

pub struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(bevy_egui::EguiPlugin {
            enable_multipass_for_primary_context: true,
        })
        .add_systems(EguiContextPass, show_ui_system)
        .add_systems(PostUpdate, set_camera_viewport.after(show_ui_system));
    }

    fn finish(&self, app: &mut App) {
        let state = UiState::new(app.world_mut());
        app.insert_resource(state);
    }
}

fn show_ui_system(world: &mut World) {
    let Ok(egui_context) = world
        .query_filtered::<&mut EguiContext, With<PrimaryWindow>>()
        .single(world)
    else {
        return;
    };
    let mut egui_context = egui_context.clone();

    world.resource_scope::<UiState, _>(|world, mut ui_state| {
        ui_state.ui(world, egui_context.get_mut())
    });
}

#[derive(Component)]
pub struct ScaleCameraViewportToEgui;

// make camera only render to view not obstructed by UI
fn set_camera_viewport(
    ui_state: Res<UiState>,
    primary_window: Query<&mut Window, With<PrimaryWindow>>,
    egui_settings: Single<&EguiContextSettings>,
    mut cam: Single<&mut Camera, With<ScaleCameraViewportToEgui>>,
) {
    let Ok(window) = primary_window.single() else {
        return;
    };

    let scale_factor = window.scale_factor() * egui_settings.scale_factor;

    let viewport_pos = ui_state.viewport_rect.left_top().to_vec2() * scale_factor;
    let viewport_size = ui_state.viewport_rect.size() * scale_factor;

    let physical_position = UVec2::new(viewport_pos.x as u32, viewport_pos.y as u32);
    let physical_size = UVec2::new(viewport_size.x as u32, viewport_size.y as u32);

    // The desired viewport rectangle at its offset in "physical pixel space"
    let rect = physical_position + physical_size;

    let window_size = window.physical_size();
    // wgpu will panic if trying to set a viewport rect which has coordinates extending
    // past the size of the render target, i.e. the physical window in our case.
    // Typically this shouldn't happen- but during init and resizing etc. edge cases might occur.
    // Simply do nothing in those cases.
    if rect.x <= window_size.x && rect.y <= window_size.y {
        cam.viewport = Some(Viewport {
            physical_position,
            physical_size,
            depth: 0.0..1.0,
        });
    }
}

#[derive(Resource)]
struct UiState {
    dock_state: DockState<AppTab>,
    viewport_rect: egui::Rect,
    tab_state: TabViewerState, //gizmo: Gizmo,
}

impl UiState {
    pub fn new(world: &mut World) -> Self {
        let mut dock_state = DockState::new(vec![AppTab::GameView]);
        let tree = dock_state.main_surface_mut();
        let [_viewport, _inspector] =
            tree.split_right(NodeIndex::root(), 0.75, vec![AppTab::Harmonics]);

        let tab_state = TabViewerState {
            system_state: SystemState::new(world),
        };

        Self {
            dock_state,
            tab_state,
            // selected_entities: SelectedEntities::default(),
            // selection: InspectorSelection::Entities,
            viewport_rect: egui::Rect::NOTHING,
            //gizmo: Gizmo::default(),
        }
    }

    fn ui(&mut self, world: &mut World, ctx: &mut egui::Context) {
        let mut tab_viewer = TabViewer {
            world,
            viewport_rect: &mut self.viewport_rect,
            state: &mut self.tab_state, // selected_entities: &mut self.selected_entities,
                                        // selection: &mut self.selection,
                                        //gizmo: &mut self.gizmo,
        };
        DockArea::new(&mut self.dock_state)
            .style(Style::from_egui(ctx.style().as_ref()))
            .show(ctx, &mut tab_viewer);
    }
}

#[derive(Debug)]
enum AppTab {
    GameView,
    Harmonics,
}

#[allow(clippy::type_complexity)]
struct TabViewerState {
    system_state: SystemState<(
        Query<
            'static,
            'static,
            (
                &'static BakedSphericalHarmonic,
                &'static mut SphericalHarmonicParameters,
            ),
        >,
        Res<'static, EguiUserTextures>,
    )>,
}

struct TabViewer<'a> {
    state: &'a mut TabViewerState,
    world: &'a mut World,
    // selected_entities: &'a mut SelectedEntities,
    // selection: &'a mut InspectorSelection,
    viewport_rect: &'a mut egui::Rect,
    //gizmo: &'a mut Gizmo,
}

impl egui_dock::TabViewer for TabViewer<'_> {
    type Tab = AppTab;

    fn ui(&mut self, ui: &mut egui_dock::egui::Ui, window: &mut Self::Tab) {
        let (mut harmonics, egui_user_textures) = self.state.system_state.get_mut(self.world);

        match window {
            AppTab::GameView => {
                *self.viewport_rect = ui.clip_rect();

                //draw_gizmo(ui, self.gizmo, self.world, self.selected_entities);
            }
            AppTab::Harmonics => {
                for (texture, mut params) in harmonics.iter_mut() {
                    let id = egui_user_textures
                        .image_id(&texture.image)
                        .expect("Spherical Harmonic Texture should be present");

                    egui::Image::new(egui::load::SizedTexture::new(id, egui::vec2(1000.0, 500.0)))
                        .maintain_aspect_ratio(true)
                        .max_size(ui.available_size())
                        .ui(ui);

                    for l in 0..3i32 {
                        ui.label(format!("Degree {l}"));

                        egui::Grid::new(format!("Degree {l}")).show(ui, |ui| {
                            for m in -l..=l {
                                let idx = l.pow(2) + (m + l);
                                let i = &mut params.parameters[usize::try_from(idx).unwrap()];

                                {
                                    let mut job = LayoutJob::default();
                                    job.append(
                                        "Y",
                                        0.0,
                                        TextFormat {
                                            font_id: FontId::proportional(18.0),
                                            italics: true,
                                            ..default()
                                        },
                                    );
                                    job.append(
                                        &format!("{l}"),
                                        0.0,
                                        TextFormat {
                                            font_id: FontId::proportional(9.0),
                                            ..default()
                                        },
                                    );
                                    job.append(
                                        &format!("{m}"),
                                        0.0,
                                        TextFormat {
                                            valign: Align::TOP,
                                            font_id: FontId::proportional(9.0),
                                            ..default()
                                        },
                                    );
                                    ui.label(job);
                                }

                                ui.horizontal(|ui| {
                                    let edit = DragValue::new(i).speed(0.01);
                                    ui.add(edit);

                                    if ui.button("↺").clicked() {
                                        *i = 0.0;
                                    }
                                });
                                ui.end_row();
                            }
                        });
                    }
                    for i in params.parameters.iter_mut() {}
                }
            }
        }
    }

    fn title(&mut self, window: &mut Self::Tab) -> egui_dock::egui::WidgetText {
        format!("{window:?}").into()
    }

    fn clear_background(&self, window: &Self::Tab) -> bool {
        !matches!(window, AppTab::GameView)
    }
}
