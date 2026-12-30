use gpui_kit::component::{
    Theme,
    ThemeRegistry,
};
use gpui_kit::*;
use std::path::PathBuf;

pub fn init_theme(cx: &mut App) {
    let theme_name = SharedString::from("Molokai Light");

    // 指定のディレクトリを監視し、テーマを自動適用する
    ThemeRegistry::watch_dir(
        PathBuf::from("./themes"),
        cx,
        move |cx| {
            if let Some(config) =
                ThemeRegistry::global(cx)
                    .themes()
                    .get(&theme_name)
                    .cloned()
            {
                Theme::global_mut(cx)
                    .apply_config(&config);
            }
        },
    )
    .expect("Failed to load themes");
}
