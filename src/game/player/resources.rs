use bevy::prelude::*;
use bevy_asset_loader::prelude::*;

#[derive(AssetCollection, Resource)]
pub struct PlayerAssets {
    #[asset(path = "sprites/smurfs/smurfette_walk.png")]
    pub texture: Handle<Image>,

    #[asset(texture_atlas_layout(
        tile_size_x = 130,
        tile_size_y = 240,
        columns = 8,
        rows = 1,
        padding_x = 0,
        padding_y = 1,
        offset_x = 1,
        offset_y = 350
    ))]
    pub layout: Handle<TextureAtlasLayout>,
}
