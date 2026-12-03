fn vanilla_map(game: &crate::game::ClientGame<'_>) {
    // The maps on screen, every few frames: their pictures as this client holds them, whatever
    // server sent them.
    let ids = mod_universal_viewer::vanilla_map_poll();
    if ids.is_empty() {
        return;
    }
    // The game's own colour for every packed map colour id, so the mod ships no colour table.
    let palette: ::std::vec::Vec<[u8; 4]> = (0..=255u8)
        .map(::sunrise_gameplay_common::game::maps::packed_rgba)
        .collect();
    mod_universal_viewer::vanilla_map_palette(&palette);
    for id in ids {
        if let Some(map) = game.common.maps.data.get(&id) {
            mod_universal_viewer::vanilla_map_info(id, map.scale as i8, map.locked);
            mod_universal_viewer::vanilla_map_offer(id, &map.colors);
        }
    }
}
