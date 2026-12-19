pub const WORLD_W: usize = 34;
pub const WORLD_H: usize = 16;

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
    pub const HOTBAR: [Block; 9] = [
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

    pub fn hex(self) -> u32 {
        match self {
            Block::Air => 0x000000,
            Block::Grass => 0x55a630,
            Block::Dirt => 0x7f5539,
            Block::Stone => 0x7d8597,
            Block::Wood => 0x6c462f,
            Block::Leaves => 0x2b9348,
            Block::Plank => 0xc69c6d,
            Block::Glass => 0xa8dadc,
            Block::Torch => 0xffc300,
            Block::Diamond => 0x00d4ff,
            Block::Water => 0x2196f3,
        }
    }

    pub fn name(self) -> &'static str {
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
}

pub struct MinecraftState {
    pub blocks: [[Block; WORLD_W]; WORLD_H],
    pub player_x: usize,
    pub player_y: usize,
    pub selected_slot: usize,
    pub day_mode: bool,
    pub creative: bool,
    pub inventory: [u32; 9],
    pub seed: u32,
}

impl MinecraftState {
    pub fn new() -> Self {
        let mut s = Self {
            blocks: [[Block::Air; WORLD_W]; WORLD_H],
            player_x: 8,
            player_y: 4,
            selected_slot: 0,
            day_mode: true,
            creative: true,
            inventory: [20, 20, 20, 12, 16, 16, 10, 8, 2],
            seed: 1,
        };
        s.generate();
        s
    }

    pub fn generate(&mut self) {
        self.blocks = [[Block::Air; WORLD_W]; WORLD_H];
        let s = self.seed as f32;
        for x in 0..WORLD_W {
            let ground = (8.0 + ((x as f32 * 0.32 + s).sin() * 2.0)).round().clamp(6.0, 11.0) as usize;
            for y in ground..WORLD_H {
                self.blocks[y][x] = if y == ground {
                    Block::Grass
                } else if y < ground + 2 {
                    Block::Dirt
                } else if y > 12 && (x.wrapping_mul(31) ^ y.wrapping_mul(17) ^ self.seed as usize) % 11 == 0 {
                    Block::Diamond
                } else {
                    Block::Stone
                };
            }
            if (19..=23).contains(&x) && ground > 9 {
                for y in 9..ground {
                    self.blocks[y][x] = Block::Water;
                }
            }
            if x > 2 && x < WORLD_W - 2 && x % 10 == 5 && self.blocks[ground][x] == Block::Grass {
                for h in 1..=3 {
                    if ground >= h {
                        self.blocks[ground - h][x] = Block::Wood;
                    }
                }
                let top = ground.saturating_sub(3);
                for dx in -1i32..=1 {
                    let tx = (x as i32 + dx) as usize;
                    if self.blocks[top][tx] == Block::Air {
                        self.blocks[top][tx] = Block::Leaves;
                    }
                    if top > 0 && self.blocks[top - 1][tx] == Block::Air {
                        self.blocks[top - 1][tx] = Block::Leaves;
                    }
                }
            }
        }
        self.player_x = 8;
        self.player_y = 2;
        self.apply_gravity();
    }

    pub fn apply_gravity(&mut self) {
        while self.player_y + 1 < WORLD_H
            && matches!(self.blocks[self.player_y + 1][self.player_x], Block::Air | Block::Water | Block::Torch)
        {
            self.player_y += 1;
        }
    }

    pub fn move_player(&mut self, dx: i32, jump: bool) {
        let nx = (self.player_x as i32 + dx).clamp(0, WORLD_W as i32 - 1) as usize;
        if matches!(self.blocks[self.player_y][nx], Block::Air | Block::Water | Block::Torch) {
            self.player_x = nx;
        }
        if jump && self.player_y > 0 {
            self.player_y -= 1;
        } else {
            self.apply_gravity();
        }
    }

    pub fn break_block(&mut self, x: usize, y: usize) {
        let old = self.blocks[y][x];
        if old != Block::Air {
            self.blocks[y][x] = Block::Air;
            if let Some(i) = Block::HOTBAR.iter().position(|&b| b == old) {
                self.inventory[i] += 1;
            }
            self.apply_gravity();
        }
    }

    pub fn place_block(&mut self, x: usize, y: usize) {
        if matches!(self.blocks[y][x], Block::Air | Block::Water) {
            let b = Block::HOTBAR[self.selected_slot];
            if self.creative || self.inventory[self.selected_slot] > 0 {
                self.blocks[y][x] = b;
                if !self.creative {
                    self.inventory[self.selected_slot] =
                        self.inventory[self.selected_slot].saturating_sub(1);
                }
            }
        }
    }
}
