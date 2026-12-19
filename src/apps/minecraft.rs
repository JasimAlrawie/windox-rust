use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

use crate::theme::Palette;

const WORLD_W: usize = 72;
const WORLD_H: usize = 32;
const TILE: f32 = 22.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Air,
    Grass,
    Dirt,
    Stone,
    Wood,
    Leaves,
    Plank,
    Glass,
    Torch,
    Diamond,
    Water,
}

impl Block {
    const HOTBAR: [Block; 9] = [
        Block::Grass,
        Block::Dirt,
        Block::Stone,
        Block::Wood,
        Block::Leaves,
        Block::Plank,
        Block::Glass,
        Block::Torch,
        Block::Diamond,
    ];

    fn color(self) -> Color32 {
        match self {
            Block::Air => Color32::TRANSPARENT,
            Block::Grass => Color32::from_rgb(0x55, 0xa6, 0x30),
            Block::Dirt => Color32::from_rgb(0x7f, 0x55, 0x39),
            Block::Stone => Color32::from_rgb(0x7d, 0x85, 0x97),
            Block::Wood => Color32::from_rgb(0x6c, 0x46, 0x2f),
            Block::Leaves => Color32::from_rgb(0x2b, 0x93, 0x48),
            Block::Plank => Color32::from_rgb(0xc6, 0x9c, 0x6d),
            Block::Glass => Color32::from_rgba_unmultiplied(0xa8, 0xda, 0xdc, 165),
            Block::Torch => Color32::from_rgb(0xff, 0xc3, 0x00),
            Block::Diamond => Color32::from_rgb(0x00, 0xd4, 0xff),
            Block::Water => Color32::from_rgba_unmultiplied(0x21, 0x96, 0xf3, 175),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Block::Air => "Air",
            Block::Grass => "Grass",
            Block::Dirt => "Dirt",
            Block::Stone => "Stone",
            Block::Wood => "Wood",
            Block::Leaves => "Leaves",
            Block::Plank => "Plank",
            Block::Glass => "Glass",
            Block::Torch => "Torch",
            Block::Diamond => "Diamond",
            Block::Water => "Water",
        }
    }

    fn solid(self) -> bool {
        !matches!(self, Block::Air | Block::Water | Block::Torch)
    }

    fn hotbar_index(self) -> Option<usize> {
        Self::HOTBAR.iter().position(|&b| b == self)
    }
}

pub struct MinecraftState {
    blocks: [[Block; WORLD_W]; WORLD_H],
    player_x: f32,
    player_y: f32,
    vel_y: f32,
    on_ground: bool,
    selected_slot: usize,
    inventory: [u32; 9],
    creative: bool,
    day_mode: bool,
    seed: u32,
}

impl MinecraftState {
    pub fn new() -> Self {
        let mut s = Self {
            blocks: [[Block::Air; WORLD_W]; WORLD_H],
            player_x: 16.0,
            player_y: 10.0,
            vel_y: 0.0,
            on_ground: false,
            selected_slot: 0,
            inventory: [20, 20, 20, 12, 16, 16, 10, 8, 2],
            creative: true,
            day_mode: true,
            seed: 42,
        };
        s.generate_world();
        s
    }

    fn generate_world(&mut self) {
        self.blocks = [[Block::Air; WORLD_W]; WORLD_H];
        let s = self.seed as f32;

        for x in 0..WORLD_W {
            let fx = x as f32;
            let ground = (15.0 + ((fx * 0.22 + s * 0.1).sin() * 2.5) + ((fx * 0.09).cos() * 2.0))
                .round()
                .clamp(11.0, 21.0) as usize;

            for y in ground..WORLD_H {
                let b = if y == ground {
                    Block::Grass
                } else if y < ground + 4 {
                    Block::Dirt
                } else {
                    let hash = (x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ (self.seed as usize).wrapping_mul(1442695041)) % 100;
                    if y > 24 && hash < 6 {
                        Block::Diamond
                    } else {
                        Block::Stone
                    }
                };
                self.blocks[y][x] = b;
            }

            // Fill small lake basin
            if (38..=46).contains(&x) && ground > 16 {
                for y in 16..ground {
                    self.blocks[y][x] = Block::Water;
                }
            }

            // Simple trees
            if x > 4 && x < WORLD_W - 4 && x % 11 == 5 && self.blocks[ground][x] == Block::Grass {
                let trunk_h = 4;
                for h in 1..=trunk_h {
                    if ground >= h {
                        self.blocks[ground - h][x] = Block::Wood;
                    }
                }
                let top = ground.saturating_sub(trunk_h);
                for dy in 0..=2 {
                    for dx in -2i32..=2 {
                        let tx = (x as i32 + dx) as usize;
                        let ty = top.saturating_sub(dy);
                        if dy == 2 && dx.abs() > 1 {
                            continue;
                        }
                        if self.blocks[ty][tx] == Block::Air {
                            self.blocks[ty][tx] = Block::Leaves;
                        }
                    }
                }
            }
        }

        // Spawn player above ground
        let spawn_x = 16;
        let mut sy = 0;
        while sy < WORLD_H && !self.blocks[sy][spawn_x].solid() {
            sy += 1;
        }
        self.player_x = spawn_x as f32 + 0.5;
        self.player_y = (sy.saturating_sub(2)) as f32;
        self.vel_y = 0.0;
    }

    fn is_solid(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= WORLD_W as i32 || y >= WORLD_H as i32 {
            return true;
        }
        if y < 0 {
            return false;
        }
        self.blocks[y as usize][x as usize].solid()
    }

    fn update_physics(&mut self, ui: &Ui, dt: f32) {
        let left = ui.input(|i| i.key_down(Key::A) || i.key_down(Key::ArrowLeft));
        let right = ui.input(|i| i.key_down(Key::D) || i.key_down(Key::ArrowRight));
        let jump = ui.input(|i| i.key_down(Key::W) || i.key_down(Key::ArrowUp) || i.key_down(Key::Space));

        // Hotbar number keys 1-9
        let slot_keys = [
            Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5,
            Key::Num6, Key::Num7, Key::Num8, Key::Num9,
        ];
        for (idx, k) in slot_keys.iter().enumerate() {
            if ui.input(|i| i.key_pressed(*k)) {
                self.selected_slot = idx;
            }
        }

        let speed = 6.5;
        let mut dx = 0.0;
        if left {
            dx -= speed * dt;
        }
        if right {
            dx += speed * dt;
        }

        // Horizontal collision
        let next_x = self.player_x + dx;
        let check_x = if dx > 0.0 { next_x + 0.32 } else { next_x - 0.32 };
        let foot_y = (self.player_y + 0.9).floor() as i32;
        let head_y = (self.player_y - 0.4).floor() as i32;
        if !self.is_solid(check_x.floor() as i32, foot_y)
            && !self.is_solid(check_x.floor() as i32, head_y)
        {
            self.player_x = next_x.clamp(0.4, WORLD_W as f32 - 0.4);
        }

        // Gravity & jump
        if jump && self.on_ground {
            self.vel_y = -11.5;
            self.on_ground = false;
        }
        self.vel_y = (self.vel_y + 28.0 * dt).min(18.0);
        let next_y = self.player_y + self.vel_y * dt;

        if self.vel_y >= 0.0 {
            let bottom = (next_y + 1.0).floor() as i32;
            let px_l = (self.player_x - 0.28).floor() as i32;
            let px_r = (self.player_x + 0.28).floor() as i32;
            if self.is_solid(px_l, bottom) || self.is_solid(px_r, bottom) {
                self.player_y = bottom as f32 - 1.0;
                self.vel_y = 0.0;
                self.on_ground = true;
            } else {
                self.player_y = next_y;
                self.on_ground = false;
            }
        } else {
            let top = (next_y - 0.5).floor() as i32;
            let px = self.player_x.floor() as i32;
            if self.is_solid(px, top) {
                self.vel_y = 0.0;
            } else {
                self.player_y = next_y;
            }
        }
    }
}

pub fn render(ui: &mut Ui, state: &mut MinecraftState, palette: Palette) {
    let dt = ui.input(|i| i.unstable_dt).clamp(0.001, 0.05);
    state.update_physics(ui, dt);

    // Top control strip
    egui::Frame::none()
        .fill(palette.c1)
        .inner_margin(egui::Margin::symmetric(8.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("WASD/Arrows: Move | Space: Jump | L-Click: Break | R-Click: Place | 1-9: Block")
                        .color(palette.c5)
                        .size(12.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("New World").clicked() {
                        state.seed = state.seed.wrapping_add(17);
                        state.generate_world();
                    }
                    let day_lbl = if state.day_mode { "Day" } else { "Night" };
                    if ui.small_button(day_lbl).clicked() {
                        state.day_mode = !state.day_mode;
                    }
                    let mode_lbl = if state.creative { "Creative" } else { "Survival" };
                    if ui.small_button(mode_lbl).clicked() {
                        state.creative = !state.creative;
                    }
                });
            });
        });

    let canvas_h = (ui.available_height() - 48.0).max(160.0);
    let (canvas_rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), canvas_h), Sense::click());

    let painter = ui.painter_at(canvas_rect);

    // Sky
    let sky = if state.day_mode {
        Color32::from_rgb(0x74, 0xc0, 0xfc)
    } else {
        Color32::from_rgb(0x0b, 0x13, 0x2b)
    };
    painter.rect_filled(canvas_rect, 0.0, sky);

    // Sun or moon
    let orb_color = if state.day_mode {
        Color32::from_rgb(0xff, 0xe0, 0x66)
    } else {
        Color32::from_rgb(0xe9, 0xec, 0xef)
    };
    painter.circle_filled(
        Pos2::new(canvas_rect.right() - 70.0, canvas_rect.top() + 50.0),
        22.0,
        orb_color,
    );

    // Camera centered on player
    let world_px_w = WORLD_W as f32 * TILE;
    let world_px_h = WORLD_H as f32 * TILE;
    let cam_x = (state.player_x * TILE - canvas_rect.width() * 0.5)
        .clamp(0.0, (world_px_w - canvas_rect.width()).max(0.0));
    let cam_y = (state.player_y * TILE - canvas_rect.height() * 0.5)
        .clamp(0.0, (world_px_h - canvas_rect.height()).max(0.0));

    let origin = Pos2::new(canvas_rect.left() - cam_x, canvas_rect.top() - cam_y);

    // Draw visible blocks
    let x_start = (cam_x / TILE).floor().max(0.0) as usize;
    let x_end = ((cam_x + canvas_rect.width()) / TILE).ceil().min(WORLD_W as f32) as usize;
    let y_start = (cam_y / TILE).floor().max(0.0) as usize;
    let y_end = ((cam_y + canvas_rect.height()) / TILE).ceil().min(WORLD_H as f32) as usize;

    for y in y_start..y_end {
        for x in x_start..x_end {
            let b = state.blocks[y][x];
            if b == Block::Air {
                continue;
            }
            let r = Rect::from_min_size(
                Pos2::new(origin.x + x as f32 * TILE, origin.y + y as f32 * TILE),
                Vec2::splat(TILE),
            );
            painter.rect_filled(r, 0.0, b.color());
            if b == Block::Grass {
                let top = Rect::from_min_size(r.min, Vec2::new(TILE, 6.0));
                painter.rect_filled(top, 0.0, Color32::from_rgb(0x70, 0xe0, 0x00));
            } else if b == Block::Torch {
                painter.circle_filled(r.center(), 6.0, Color32::from_rgb(0xff, 0xd1, 0x66));
            }
            painter.rect_stroke(r, 0.0, Stroke::new(0.5_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 40)));
        }
    }

    // Hover highlight + break / place
    if let Some(pointer) = resp.hover_pos() {
        let tx = ((pointer.x - origin.x) / TILE).floor() as i32;
        let ty = ((pointer.y - origin.y) / TILE).floor() as i32;
        if tx >= 0 && tx < WORLD_W as i32 && ty >= 0 && ty < WORLD_H as i32 {
            let hrect = Rect::from_min_size(
                Pos2::new(origin.x + tx as f32 * TILE, origin.y + ty as f32 * TILE),
                Vec2::splat(TILE),
            );
            painter.rect_stroke(hrect, 0.0, Stroke::new(2.0_f32, Color32::WHITE));

            if resp.clicked() {
                let broken = state.blocks[ty as usize][tx as usize];
                if broken != Block::Air {
                    state.blocks[ty as usize][tx as usize] = Block::Air;
                    if let Some(slot) = broken.hotbar_index() {
                        state.inventory[slot] += 1;
                    }
                }
            }
            if resp.secondary_clicked() {
                let target = &mut state.blocks[ty as usize][tx as usize];
                if *target == Block::Air || *target == Block::Water {
                    let chosen = Block::HOTBAR[state.selected_slot];
                    if state.creative || state.inventory[state.selected_slot] > 0 {
                        *target = chosen;
                        if !state.creative {
                            state.inventory[state.selected_slot] =
                                state.inventory[state.selected_slot].saturating_sub(1);
                        }
                    }
                }
            }
        }
    }

    // Draw player (Steve-style mini sprite)
    let p_center_x = origin.x + state.player_x * TILE;
    let p_bottom_y = origin.y + (state.player_y + 1.0) * TILE;
    let head = Rect::from_min_size(Pos2::new(p_center_x - 7.0, p_bottom_y - 34.0), Vec2::new(14.0, 14.0));
    let torso = Rect::from_min_size(Pos2::new(p_center_x - 7.0, p_bottom_y - 20.0), Vec2::new(14.0, 12.0));
    let legs = Rect::from_min_size(Pos2::new(p_center_x - 6.0, p_bottom_y - 8.0), Vec2::new(12.0, 8.0));
    painter.rect_filled(head, 1.0, Color32::from_rgb(0xe0, 0xac, 0x69));
    painter.rect_filled(torso, 1.0, Color32::from_rgb(0x00, 0xb4, 0xd8));
    painter.rect_filled(legs, 1.0, Color32::from_rgb(0x3a, 0x0c, 0xa3));

    // Hotbar
    egui::Frame::none()
        .fill(Color32::from_rgba_unmultiplied(15, 15, 25, 230))
        .inner_margin(egui::Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, &block) in Block::HOTBAR.iter().enumerate() {
                    let selected = i == state.selected_slot;
                    let (slot_rect, slot_resp) =
                        ui.allocate_exact_size(Vec2::new(42.0, 34.0), Sense::click());
                    if slot_resp.clicked() {
                        state.selected_slot = i;
                    }
                    ui.painter().rect_filled(slot_rect, 4.0, Color32::from_rgb(35, 35, 50));
                    ui.painter().rect_filled(slot_rect.shrink(7.0), 2.0, block.color());
                    if selected {
                        ui.painter().rect_stroke(slot_rect, 4.0, Stroke::new(2.0_f32, Color32::WHITE));
                    }
                    let count_txt = if state.creative {
                        "∞".to_owned()
                    } else {
                        state.inventory[i].to_string()
                    };
                    ui.painter().text(
                        Pos2::new(slot_rect.right() - 4.0, slot_rect.bottom() - 2.0),
                        Align2::RIGHT_BOTTOM,
                        count_txt,
                        egui::FontId::proportional(10.0),
                        Color32::WHITE,
                    );
                }

                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!(
                        "{}  |  X:{:.0} Y:{:.0}",
                        Block::HOTBAR[state.selected_slot].name(),
                        state.player_x,
                        state.player_y
                    ))
                    .color(Color32::WHITE)
                    .size(13.0),
                );
            });
        });

    ui.ctx().request_repaint();
}
