
use super::set_app_data::{set_app_data, PrettyName, Image, SetApp as App};
use eframe::egui;
use std::collections::HashMap;
use super::validate_config::validate_config;
use super::run_command::run_command_from_gui;

// HOW THE FUCK IS THIS BOILER PLATE CODE JUST TO START A FUCKING SIMPLE WINDOW
// so i have app names showing, now all I have to do is set an image as a bg
// make it a button, then it will run_command(alias),
// - So basically a box, onclick, run_command(app.name)
// then I can set all the arrow keys etc, then finish everything up
//
// oh and i should do a validate_config, if invalid, then it will display that inside the window
// - because if it's brought up using ctrl+t in Hyprland, an empty window appears as of now
//
// ok so today I learned that adding an alpha channel to handle transparency only works for the colors,
// and not the windows
// if i want to make it nice and transparent for Hyprland, I will have to manage it there with windev rules or whatever



// ToDO:
// The text in the app box needs to be nicer, more modern looking etc.
// Keys, arrows to move, enter to run a selected box, letters/numbers to run the search bar

// I need to sort alphabetically too...


// -----------------------------------------------------------------------------
// Data section
// -----------------------------------------------------------------------------

fn get_gui_apps_names() -> Result<Vec<String>, (i32, String)> {

    use super::libs::lua_query;

    let output: String = lua_query("get_all_gui_app_names", vec![])?;

    Ok(output
        .lines()
        .map(str::trim)
        .filter(|name: &&str| !name.is_empty())
        .map(str::to_string)
        .collect())
}


fn get_gui_apps_data() -> Vec<App> {

    let gui_apps: Vec<String> = match get_gui_apps_names() {
        Ok(apps) => apps,
        Err(e) => {
            eprintln!("GUI app query failed ({}): {}", e.0, e.1);
            return Vec::new();
        }
    };

    let mut apps: Vec<App> = Vec::new();

    for gui_app in gui_apps {
        match set_app_data(&gui_app) {
            Ok(app) => apps.push(app),
            Err(e) => eprintln!("[WARNING] Skipping {gui_app}: {}", e.1),
        }
    }

    apps
}


// -----------------------------------------------------------------------------
// Image loading
// -----------------------------------------------------------------------------
fn _load_app_texture(
    ctx: &egui::Context,
    path: &str,
) -> Option<egui::TextureHandle> {

    let rgba: image::ImageBuffer<image::Rgba<u8>, Vec<u8>> = if path.to_lowercase().ends_with(".svg") {
        let svg_data: Vec<u8> = match std::fs::read(path) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("[WARNING] Could not read SVG {path}: {e}");
                return None;
            }
        };

        let options: resvg::usvg::Options<'_> = resvg::usvg::Options::default();

        let tree: resvg::usvg::Tree = match resvg::usvg::Tree::from_data(&svg_data, &options) {
            Ok(tree) => tree,
            Err(e) => {
                eprintln!("[WARNING] Could not parse SVG {path}: {e}");
                return None;
            }
        };

        let size: resvg::tiny_skia::IntSize = tree.size().to_int_size();

        let mut pixmap: resvg::tiny_skia::Pixmap = match resvg::tiny_skia::Pixmap::new(
            size.width(),
            size.height(),
        ) {
            Some(pixmap) => pixmap,
            None => {
                eprintln!("[WARNING] Could not allocate SVG image {path}");
                return None;
            }
        };

        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::default(),
            &mut pixmap.as_mut(),
        );

        image::RgbaImage::from_raw(
            pixmap.width(),
            pixmap.height(),
            pixmap.take(),
        )?
    } 
    else {
        match image::open(path) {
            Ok(decoded) => decoded.to_rgba8(),
            Err(e) => {
                eprintln!("[WARNING] Could not load image {path}: {e}");
                return None;
            }
        }
    };

    let size: [usize; 2] = [rgba.width() as usize, rgba.height() as usize];

    let color_image: egui::ColorImage =
        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());

    Some(ctx.load_texture(
        path.to_string(),
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}



// -----------------------------------------------------------------------------
// Window configuration
// -----------------------------------------------------------------------------
struct ReFLX{
    apps: Vec<App>,
    win_height: f32,
    win_width: f32,
    win_padding: f32,
    app_padding: f32,
    app_textures: HashMap<String, Option<egui::TextureHandle>>,
    selected_app: Option<usize>,
    search_text: String,
    search_bar: SearchBar,
    config_error: Option<String>,
    keyboard_navigation: bool,
    search_focused: bool,
}


impl Default for ReFLX{
    fn default() -> Self {
        
        let config_error: Option<String> = validate_config().err().map(|e: (i32, String)| e.1);

        let apps: Vec<App> = if config_error.is_none() {
            get_gui_apps_data()
        } else {
            Vec::new()
        };

        Self {
            apps,
            win_height: 600.0,
            win_width: 535.0,
            win_padding: 15.0,
            app_padding: 5.0,
            app_textures: HashMap::new(),
            selected_app: None,
            search_text: String::new(),
            
            search_bar: SearchBar {
                height: 38.0,
                padding: 10.0,
                corner_radius: 8.0,
                background_color: egui::Color32::from_rgba_unmultiplied(255, 255, 255, 12),
                border_color: egui::Color32::from_rgb(100, 85, 120),
                border_width: 1.0,
            },
            
            config_error,
            keyboard_navigation:    false,
            search_focused:         false
        }
    }
}



// -----------------------------------------------------------------------------
// Warning text
// -----------------------------------------------------------------------------
struct WarningText {
    text: String,
    font_size: f32,
    top_padding: f32,
    left_padding: f32,
}

fn _ui_set_warning(ui: &mut egui::Ui, text: &str) {

    let available: egui::Vec2 = ui.available_size();

    let warning: WarningText = WarningText {
        text: text.to_string(),
        font_size: (available.y * 0.08).clamp(14.0, 28.0),
        top_padding: available.y * 0.05,
        left_padding: available.x * 0.05,
    };

    ui.add_space(warning.top_padding);

    ui.horizontal(|ui: &mut egui::Ui| {
        ui.add_space(warning.left_padding);

        ui.label(
            egui::RichText::new(&warning.text)
                .size(warning.font_size),
        );
    });
}




// -----------------------------------------------------------------------------
// Search bar
// -----------------------------------------------------------------------------
struct SearchBar{
    height: f32,
    padding: f32,
    corner_radius: f32,
    background_color: egui::Color32,
    border_color: egui::Color32,
    border_width: f32,
    //active_search: &'a mut bool,
}

fn _ui_search_bar(
    ui: &mut egui::Ui,
    search_bar: &SearchBar,
    search_text: &mut String,
    width: f32,
    tab_pressed: bool,
) -> bool {

    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, search_bar.height),
        egui::Sense::hover(),
    );

    let painter: &egui::Painter = ui.painter();

    painter.rect_filled(
        rect,
        search_bar.corner_radius,
        search_bar.background_color,
    );

    painter.rect_stroke(
        rect,
        search_bar.corner_radius,
        egui::Stroke::new(
            search_bar.border_width,
            search_bar.border_color,
        ),
        egui::StrokeKind::Inside,
    );

    let inner_rect: egui::Rect = rect.shrink(search_bar.padding);

    let mut search_focused: bool = false;
    let search_id: egui::Id = ui.make_persistent_id("search_bar");

    ui.scope_builder(
        egui::UiBuilder::new().max_rect(inner_rect),
        |ui: &mut egui::Ui| {
            ui.horizontal_centered(|ui: &mut egui::Ui| {
                ui.label("⌕");

                search_focused = ui.ctx().memory(|memory| {
                    memory.has_focus(search_id)
                });

                let _response: egui::Response = ui.add(
                    egui::TextEdit::singleline(search_text)
                        .id(search_id)
                        .cursor_at_end(true)
                        .lock_focus(true)
                        .hint_text("Search apps...")
                        .desired_width(ui.available_width()),
                );


                if tab_pressed {

                    if search_focused {
                        ui.ctx().memory_mut(|memory: &mut egui::Memory| {
                            memory.surrender_focus(search_id);
                        });

                        search_focused = false;
                    } 
                    else {

                        ui.ctx().memory_mut(|memory: &mut egui::Memory| {
                            memory.request_focus(search_id);
                        });

                        if let Some(mut state) =
                            egui::TextEdit::load_state(ui.ctx(), search_id)
                        {
                            let cursor: egui::text::CCursor =
                                egui::text::CCursor::end_of_str(search_text);

                            state.cursor.set_char_range(Some(
                                egui::text::CCursorRange::one(cursor),
                            ));

                            state.store(ui.ctx(), search_id);
                        }

                        search_focused = true;
                    }
                }
            });
        },
    );

    search_focused
}


fn update_search_bar(ui: &mut egui::Ui, search_text: &mut String, search_focused: bool) {
    
    ui.input(|input: &egui::InputState| {
        
        if search_focused{
            return
        }

        for event in &input.events {
            
            match event {
                
                egui::Event::Text(text) => {
                    search_text.push_str(text);
                }
                
                egui::Event::Key {
                    key: egui::Key::Backspace,
                    pressed: true,
                    repeat: _,
                    ..
                } => {
                    search_text.pop();
                }
                
                egui::Event::Key {
                    key: egui::Key::ArrowUp,
                    pressed: true,
                    repeat: _,
                    ..    
                } => {
                    break;
                }
                
                egui::Event::Key {
                    key: egui::Key::ArrowDown,
                    pressed: true,
                    repeat: _,
                    ..    
                } => {
                    break;
                }
                
                egui::Event::Key {
                    key: egui::Key::ArrowLeft,
                    pressed: true,
                    repeat: _,
                    ..    
                } => {
                    break;
                }
                
                egui::Event::Key {
                    key: egui::Key::ArrowRight,
                    pressed: true,
                    repeat: _,
                    ..    
                } => {
                    break;
                }

                // not sure to add this, cuz there was a weird disappearance of text that looked like shit, so will see...
                // egui::Event::Key {
                //     key: egui::Key::Enter,
                //     pressed: true,
                //     repeat: _,
                //     ..
                // } => {}

                _ => {}
            }
        }
    });

    // Weird behaviour, selection not working great or double inputs in the search bar when using the mouse
}


// -----------------------------------------------------------------------------
// App tiles
// -----------------------------------------------------------------------------
struct AppBox<'a, T> {
    size: egui::Vec2,
    size_on_hover: egui::Vec2,

    color: egui::Color32,
    corner_radius: f32,

    image: T,
    app_name: &'a str,

    image_inset: f32,
    image_height_fraction: f32,
    image_corner_fraction: f32,

    border_color: egui::Color32,
    border_width: f32,

    highlight_color: egui::Color32,
    shadow_color: egui::Color32,
    shadow_offset: f32,
}


fn _ui_app_box(
    ui: &mut egui::Ui,
    image: Option<&egui::TextureHandle>,
    app_name: &str,
    tile_size: f32,
    selected: bool,
    keyboard_navigation: &mut bool
) -> egui::Response {

    let hover_scale: f32 = 1.04;

    let app_box: AppBox<'_, Option<&egui::TextureHandle>> = AppBox {
        size: egui::vec2(tile_size, tile_size),
        size_on_hover: egui::vec2(
            tile_size * hover_scale,
            tile_size * hover_scale,
        ),

        color: egui::Color32::from_rgba_unmultiplied(255, 0, 255, 0),
        corner_radius: 10.0,

        image,
        app_name,

        image_inset: 3.0,
        image_height_fraction: 0.85,
        image_corner_fraction: 0.75,

        border_color: egui::Color32::from_rgb(130, 115, 160),
        border_width: 1.2,

        highlight_color: egui::Color32::from_rgb(185, 135, 255),
        shadow_color: egui::Color32::from_rgba_unmultiplied(12, 18, 28, 45),
        shadow_offset: 3.0,
    };

    let (layout_rect, response) = ui.allocate_exact_size(
        app_box.size_on_hover,
        egui::Sense::click(),
    );

    let highlighted: bool = if *keyboard_navigation {
        selected
    } else {
        response.hovered()
    };

    let size: egui::Vec2 = if highlighted {
        app_box.size_on_hover
    } else {
        app_box.size
    };

    let rect: egui::Rect = egui::Rect::from_center_size(layout_rect.center(), size);
    let painter: &egui::Painter = ui.painter();

    // Shadow.
    painter.rect_filled(
        rect.translate(egui::vec2(0.0, app_box.shadow_offset)),
        app_box.corner_radius,
        app_box.shadow_color,
    );

    // Tile background.
    painter.rect_filled(
        rect,
        app_box.corner_radius,
        app_box.color,
    );

    // Image dimensions.
    let image_height: f32 = rect.height() * app_box.image_height_fraction;
    let inset: f32 = app_box.image_inset;

    let image_rect: egui::Rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + inset, rect.top() + inset),
        egui::pos2(
            rect.right() - inset,
            rect.top() + image_height - inset,
        ),
    );

    if let Some(texture) = app_box.image {
        let image_rect: egui::Rect = image_rect;
        let radius: f32 = (app_box.corner_radius * app_box.image_corner_fraction)
            .min(image_rect.width() / 2.0)
            .min(image_rect.height());

        let uv: egui::Rect = egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(1.0, 1.0),
        );

        let segments: i32 = 32;
        let mut mesh: egui::Mesh = egui::Mesh::with_texture(texture.id());

        mesh.vertices.push(egui::epaint::Vertex {
            pos: image_rect.center(),
            uv: uv.center(),
            color: egui::Color32::WHITE,
        });

        let mut points: Vec<(egui::Pos2, egui::Pos2)> = Vec::new();

        // Top edge.
        points.push((
            egui::pos2(image_rect.left() + radius, image_rect.top()),
            egui::pos2(radius / image_rect.width(), 0.0),
        ));

        points.push((
            egui::pos2(image_rect.right() - radius, image_rect.top()),
            egui::pos2(1.0 - radius / image_rect.width(), 0.0),
        ));

        // Top-right rounded corner.
        for i in 0..=segments {
            let angle: f32 = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::FRAC_PI_2 * i as f32 / segments as f32;

            let x: f32 = image_rect.right() - radius + radius * angle.cos();
            let y: f32 = image_rect.top() + radius + radius * angle.sin();

            points.push((
                egui::pos2(x, y),
                egui::pos2(
                    (x - image_rect.left()) / image_rect.width(),
                    (y - image_rect.top()) / image_rect.height(),
                ),
            ));
        }

        // Square bottom corners.
        points.push((
            image_rect.right_bottom(),
            egui::pos2(1.0, 1.0),
        ));

        points.push((
            image_rect.left_bottom(),
            egui::pos2(0.0, 1.0),
        ));

        // Left edge.
        points.push((
            egui::pos2(image_rect.left(), image_rect.top() + radius),
            egui::pos2(0.0, radius / image_rect.height()),
        ));

        // Top-left rounded corner.
        for i in 0..=segments {
            let angle: f32 = std::f32::consts::PI
                + std::f32::consts::FRAC_PI_2 * i as f32 / segments as f32;

            let x: f32 = image_rect.left() + radius + radius * angle.cos();
            let y: f32 = image_rect.top() + radius + radius * angle.sin();

            points.push((
                egui::pos2(x, y),
                egui::pos2(
                    (x - image_rect.left()) / image_rect.width(),
                    (y - image_rect.top()) / image_rect.height(),
                ),
            ));
        }

        for (pos, uv) in &points {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: *pos,
                uv: *uv,
                color: egui::Color32::WHITE,
            });
        }

        for i in 0..points.len() {
            let current: u32 = i as u32 + 1;
            let next: u32 = ((i + 1) % points.len()) as u32 + 1;

            mesh.indices.extend_from_slice(&[0, current, next]);
        }

        painter.add(mesh);
    }

    // Border.
    painter.rect_stroke(
        rect,
        app_box.corner_radius,
        egui::Stroke::new(app_box.border_width, app_box.border_color),
        egui::StrokeKind::Inside,
    );

    // Selection / hover glow.
    if highlighted {
        for (margin, alpha) in [(3.0, 45), (6.0, 30), (9.0, 20)] {
            painter.rect_stroke(
                rect.expand(margin),
                app_box.corner_radius + margin,
                egui::Stroke::new(
                    2.0,
                    egui::Color32::from_rgba_unmultiplied(
                        app_box.highlight_color.r(),
                        app_box.highlight_color.g(),
                        app_box.highlight_color.b(),
                        alpha,
                    ),
                ),
                egui::StrokeKind::Outside,
            );
        }
    }

    // App name.
    let name_rect: egui::Rect = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + image_height),
        rect.max,
    );

    painter.text(
        name_rect.center(),
        egui::Align2::CENTER_CENTER,
        &app_box.app_name,
        egui::FontId::proportional((tile_size * 0.09).max(10.0)),
        egui::Color32::WHITE,
    );

    response
}



// -----------------------------------------------------------------------------
// Background
// -----------------------------------------------------------------------------
fn _ui_set_background(ui: &mut egui::Ui) {

    let rect: egui::Rect = ui.max_rect();
    let painter: egui::Painter = ui.painter().with_clip_rect(rect);

    let top: egui::Color32 = egui::Color32::from_rgb(70, 45, 75);
    let middle: egui::Color32 = egui::Color32::from_rgb(25, 25, 30);
    let bottom: egui::Color32 = egui::Color32::from_rgb(15, 15, 18);

    let steps: i32 = 360;

    for i in 0..steps {
        let t: f32 = i as f32 / steps as f32;

        let color: egui::Color32 = if t < 0.55 {
            top.linear_multiply(1.0 - t / 0.55)
                + middle.linear_multiply(t / 0.55)
        } else {
            let t: f32 = (t - 0.55) / 0.45;
            middle.linear_multiply(1.0 - t)
                + bottom.linear_multiply(t)
        };

        let y1: f32 = rect.top() + rect.height() * i as f32 / steps as f32;
        let y2: f32 = rect.top() + rect.height() * (i + 1) as f32 / steps as f32;

        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), y1),
                egui::pos2(rect.right(), y2),
            ),
            0.0,
            color,
        );
    }
}


// -----------------------------------------------------------------------------
// App grid
// -----------------------------------------------------------------------------
fn _ui_set_apps(
    ui: &mut egui::Ui,
    apps: &[App],
    selected_app: &mut Option<usize>,
    app_textures: &HashMap<String, Option<egui::TextureHandle>>,
    search_text: &str,
    app_padding: f32,
    ctx: &egui::Context,
    config_error: Option<&str>,
    keyboard_navigation: &mut bool,
    search_focused: bool,
) {

    // ok so this has to be up here, because if there is a config error, it wouldn't close with escape
    if ctx.input(|input:&egui::InputState| input.key_pressed(egui::Key::Escape)){
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    //if validation fails, then display warning text
    //has to be before the app.empty() check for obvious reasons.
    if let Some(error) = config_error {
        _ui_set_warning(ui, "⚠ Invalid Config Error:");
        _ui_set_warning(ui, error);
        return;
    }

    if apps.is_empty() {
        _ui_set_warning(ui, "⚠ No valid GUI apps available!");
        return;
    }


    let query: String = search_text.trim().to_lowercase();

    let mut filtered_apps: Vec<(usize, &App, String)> = apps
        .iter()
        .enumerate()
        .filter(|(_, app)| app.valid)
        .map(|(index, app)| {
            let app_display_name: String = match &app.pretty_name {
                PrettyName::Some(name) => name.clone(),
                PrettyName::None => app.name.clone(),
            };

            (index, app, app_display_name.to_lowercase())
        })
        .filter(|(_, _, name)| name.contains(&query))
        .collect();

    filtered_apps.sort_by(|a: &(usize, &App, String), b: &(usize, &App, String)| a.2.cmp(&b.2));

    if let Some(current) = *selected_app {
        if !filtered_apps.iter().any(|(index, _, _)| *index == current) {
            *selected_app = filtered_apps.first().map(|(index, _, _)| *index);
        }
    }

    if filtered_apps.is_empty() {
        _ui_set_warning(ui, "⚠ No apps match your search.");
        return;
    }

    let spacing: f32 = app_padding * 2.0;
    let base_tile_size: f32 = 150.0;
    let hover_scale: f32 = 1.04;
    let margin_left: f32 = app_padding * 3.0;
    let margin_right: f32 = app_padding;

    let available_width: f32 =
        (ui.available_width() - margin_left - margin_right).max(1.0);

    let max_tile_size: f32 = base_tile_size * hover_scale;

    let columns: usize = (
        ((available_width + spacing) / (max_tile_size + spacing)).floor() as usize
    )
    .max(1);

    
    let tile_size: f32 = (
        (available_width - spacing * columns.saturating_sub(1) as f32)
            / (columns as f32 * hover_scale)
    )
    .min(base_tile_size)
    .max(1.0);


    let pressed: [bool; 4] = if search_focused {
    [false; 4]
    } else {
        ctx.input(|input: &egui::InputState| {
            [
                input.key_pressed(egui::Key::ArrowUp),
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::ArrowLeft),
                input.key_pressed(egui::Key::ArrowRight),
            ]
        })
    };
    
    ctx.input_mut(|input: &mut egui::InputState| {
        if pressed[0] {
            input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp);
        }
    });


    if pressed.iter().any(|&key| key) {
    // Arrow-key navigation is now active.
        *keyboard_navigation = true; // ok now why does compiler recommend * and why does it work?
    }

    if ctx.input(|input: &egui::InputState| input.pointer.delta() != egui::Vec2::ZERO) {
        *keyboard_navigation = false;
    }   


    if let Some(current) = *selected_app {

        if let Some(position) = filtered_apps
            .iter()
            .position(|(index, _, _)| *index == current)
        {
            let next: Option<usize> = if pressed[0] {
                position.checked_sub(columns)
            } else if pressed[1] {
                (position + columns < filtered_apps.len())
                    .then_some(position + columns)
            } else if pressed[2] {
                position.checked_sub(1)
            } else if pressed[3] {
                (position + 1 < filtered_apps.len()).then_some(position + 1)
            } else {
                None
            };

            if let Some(next) = next {
                *selected_app = Some(filtered_apps[next].0);
            }
        }
    } 
    else if let Some((index, _, _)) = filtered_apps.first() {
        *selected_app = Some(*index);
    }


    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing = egui::vec2(spacing, spacing);

            for row in filtered_apps.chunks(columns) {
                ui.horizontal(|ui: &mut egui::Ui| {
                    ui.add_space(margin_left);

                    for (app_index, app, _) in row {

                        let selected: bool = *keyboard_navigation
                            && *selected_app == Some(*app_index);    

                            let texture: Option<&egui::TextureHandle> = match &app.image {
                            Image::Some(path) => app_textures
                                .get(path)
                                .and_then(|texture: &Option<egui::TextureHandle>| texture.as_ref()),
                            Image::None => None,
                        };

                        let app_display_name: String = match &app.pretty_name {
                            PrettyName::Some(name) => name.chars().take(20).collect(),
                            PrettyName::None => app.name.chars().take(20).collect(),
                        };

                        let response: egui::Response = _ui_app_box(
                            ui,
                            texture,
                            &app_display_name,
                            tile_size,
                            selected,
                            keyboard_navigation,
                        );

                        if selected && *keyboard_navigation {
                            ui.scroll_to_rect(response.rect, None);
                        }

                       let mouse_clicked: bool = response.clicked()
                            && ctx.input(|input: &egui::InputState| {
                                input.pointer.button_clicked(egui::PointerButton::Primary)
                            });

                        let enter_pressed: bool = ctx.input(|input: &egui::InputState| {
                            input.key_pressed(egui::Key::Enter)
                        });

                        if mouse_clicked ||
                            (enter_pressed
                                && if *keyboard_navigation {
                                    *selected_app == Some(*app_index)
                                } else {
                                    response.hovered()
                                }
                            )
                        {
                            let _ = run_command_from_gui(&app.name, &[]);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                });
            }
        });
}



// -----------------------------------------------------------------------------
// Main window
// -----------------------------------------------------------------------------
impl eframe::App for ReFLX {
    
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        egui::CentralPanel::default().show(ui, |ui: &mut egui::Ui| {
        // Load each configured image once.
        for app in &self.apps {

            if let Image::Some(path) = &app.image {
                self.app_textures.entry(path.clone()).or_insert_with(|| {
                    _load_app_texture(ui.ctx(), path)
                });
            }
        }

        _ui_set_background(ui);

        let tab_pressed: bool = ui.input_mut(|input: &mut egui::InputState| {
            input.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
        });

        update_search_bar(ui, &mut self.search_text, self.search_focused);

        // Top padding.
        ui.add_space(self.win_padding);

        let search_width: f32 = (ui.available_width() - 2.0 * self.win_padding).max(1.0);


        ui.horizontal(|ui: &mut egui::Ui| {
            ui.add_space(self.win_padding);

            self.search_focused = _ui_search_bar(
                ui,
                &self.search_bar,
                &mut self.search_text,
                search_width,
                tab_pressed,
            );
        });

        // Space between search and grid.
        ui.add_space(self.win_padding);
        let ctx: egui::Context = ui.ctx().clone();


            _ui_set_apps(
                ui,
                &self.apps,
                &mut self.selected_app,                
                &self.app_textures,
                &self.search_text,
                self.app_padding,
                &ctx,
                self.config_error.as_deref(), // what is this? and why does it work, and why did the compiler tell me to do this?
                &mut self.keyboard_navigation,
                self.search_focused,
            );
        });
    } 
} 



// -----------------------------------------------------------------------------
// Load icon
// -----------------------------------------------------------------------------
fn load_icon() -> egui::IconData {

    let image: image::ImageBuffer<image::Rgba<u8>, Vec<u8>> = image::load_from_memory(include_bytes!("../../assets/flx.png"))
        .expect("Failed to load window icon")
        .into_rgba8();

    let (width, height) = image.dimensions();

    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}


// -----------------------------------------------------------------------------
// Entry point
// -----------------------------------------------------------------------------
pub fn gui_run() -> eframe::Result {

    let app: ReFLX = ReFLX::default();

    let options: eframe::NativeOptions = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([app.win_width, app.win_height])
            .with_icon(std::sync::Arc::new(load_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "ReFLX",
        options,
        Box::new(move |_cc: &eframe::CreationContext<'_>| Ok(Box::new(app))),
    )
}