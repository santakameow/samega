use sola_raylib::prelude::*;
use tiled::Loader;

const SCREEN_WIDTH: i32 = 800;
const SCREEN_HEIGHT: i32 = 640;

fn main() {
    let (mut rl, thread) = sola_raylib::init()
        .size(SCREEN_WIDTH, SCREEN_HEIGHT)
        .highdpi()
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

        // draw map
        for layer in map.layers() {
            if let Some(layer) = layer.as_tile_layer() {
                for y in 0..map.height as i32 {
                    for x in 0..map.width as i32 {
                        if let Some(tile) = layer.get_tile(x, y) {
                            let texture = &textures[tile.tileset_index()];
                            let tileset = tile.get_tileset();

                            let id = tile.id();

                            let column = id % tileset.columns;
                            let row = id / tileset.columns;

                            let source = Rectangle::new(
                                (column * tileset.tile_width) as f32,
                                (row * tileset.tile_height) as f32,
                                tileset.tile_width as f32,
                                tileset.tile_height as f32,
                            );

                            let position = Vector2::new(
                                x as f32 * map.tile_width as f32,
                                y as f32 * map.tile_height as f32,
                            );

                            d.draw_texture_rec(texture, source, position, Color::WHITE);
                        }
                    }
                }
            }
        }
        // end draw
    }
}
