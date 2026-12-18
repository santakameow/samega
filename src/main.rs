use sola_raylib::prelude::*;
use tiled::Loader;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 640;

fn main() {
    let (mut rl, thread) = sola_raylib::init()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .title("hello, world")
        .build();

    let mut loader = Loader::new();
    let map = loader.load_tmx_map("assets/main.tmx").unwrap();

    let mut textures = Vec::new();
    for tileset in map.tilesets() {
        let image = tileset.image.as_ref().unwrap();
        let path = image.source.to_str().unwrap();
        let texture = rl.load_texture(&thread, path).unwrap();

        textures.push(texture);
    }

    rl.set_target_fps(60);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::GRAY);

        for layer in map.layers() {
            if let Some(layer) = layer.as_tile_layer() {
                for y in 0..map.height as i32 {
                    for x in 0..map.width as i32 {
                        if let Some(tile) = layer.get_tile(x, y) {
                            let texture = &textures[tile.tileset_index()];

                            let px = x * map.tile_height as i32;
                            let py = y * map.tile_width as i32;

                            d.draw_texture(texture, px, py, Color::WHITE);
                        }
                    }
                }
            }
        }
    }
}
