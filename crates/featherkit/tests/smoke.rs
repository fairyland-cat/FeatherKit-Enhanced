//! Offscreen UI smoke tests and optional visual screenshot capture (`FEATHERKIT_SCREENSHOTS=1`).

use std::fs;
use std::path::Path;

use cpui::{Appearance, Context, Offscreen, Theme};
use featherkit::TabKey;
use featherkit::actions;
use featherkit::registry::{TOOLS, ToolId};
use featherkit::settings::AppearancePref;
use featherkit::{FeatherKit, Page, i18n, theme};
use featherkit_core::encode::qr::encode_rgba_png;

fn render_all_pages(width: f32, height: f32, appearance: AppearancePref, collapsed: bool) {
    let mut app = FeatherKit::for_test();
    app.settings_mut().appearance = appearance;
    app.settings_mut().sidebar_collapsed = collapsed;
    let (light, dark) = theme::build_themes(app.settings());
    let mut target = Offscreen::new(width, height, 1.0).expect("offscreen target");
    let mut ctx = Context::new(light);
    ctx.set_themes(light, dark);
    ctx.set_appearance(Appearance::from(appearance));
    ctx.set_keymap(actions::default_keymap());

    // Onboarding Welcome screen
    app.settings_mut().welcome_shown = false;
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }
    app.settings_mut().welcome_shown = true;

    // Home (with smart detection banner active)
    app.settings_mut().smart_detect = true;
    assert!(app.detect_text(r#"{"featherkit": true, "tools": 33}"#));
    app.set_page(Page::Home);
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }

    // Settings panel: every page, then a search (including system titlebar mode check and
    // update states)
    app.set_settings_open(true);
    for section in 0..6 {
        app.set_settings_section_for_test(section);
        for _ in 0..3 {
            ctx.frame(&mut target, &mut app);
        }
    }
    let sample_release = featherkit_core::update::ReleaseInfo {
        tag_name: "v0.2.0".into(),
        version: featherkit_core::update::Version::parse("0.2.0").unwrap(),
        name: "FeatherKit v0.2.0".into(),
        body: "## Highlights\n- Faster startup\n- GitHub Releases updater".into(),
        html_url: featherkit_core::update::GITHUB_LATEST_RELEASE_URL.into(),
        published_at: "2026-12-06T00:00:00Z".into(),
        prerelease: false,
        draft: false,
        assets: vec![featherkit_core::update::ReleaseAsset {
            name: "FeatherKit-0.2.0-windows-x64-portable.exe".into(),
            download_url: "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.2.0/FeatherKit-0.2.0-windows-x64-portable.exe".into(),
            size: 5_242_880,
        }],
    };
    let sample_plan = featherkit_core::update::select_windows_asset(
        &sample_release,
        featherkit_core::update::InstallKind::Portable,
    );
    app.set_update_state_for_test(featherkit::updater::UpdateState::Available {
        release: Box::new(sample_release),
        plan: sample_plan,
    });
    for _ in 0..2 {
        ctx.frame(&mut target, &mut app);
    }
    app.set_update_state_for_test(featherkit::updater::UpdateState::Idle);
    app.settings_mut().use_system_titlebar = true;
    for _ in 0..2 {
        ctx.frame(&mut target, &mut app);
    }
    app.settings_mut().use_system_titlebar = false;
    app.set_settings_open(false);
    for _ in 0..12 {
        ctx.frame(&mut target, &mut app);
    }

    // Quick search palette
    app.open_quick_search();
    for _ in 0..3 {
        ctx.frame(&mut target, &mut app);
    }

    // Every registered tool (each opens a tab; the oldest tabs are closed past the cap)
    for meta in TOOLS {
        app.set_page(Page::Tool(meta.id.into()));
        for _ in 0..3 {
            ctx.frame(&mut target, &mut app);
        }
    }
}

#[test]
fn smoke_render_light_dark_wide_and_narrow() {
    i18n::translations().install();
    render_all_pages(1200.0, 780.0, AppearancePref::Light, false);
    render_all_pages(1200.0, 780.0, AppearancePref::Dark, false);
    render_all_pages(1200.0, 780.0, AppearancePref::Light, true);
    render_all_pages(880.0, 620.0, AppearancePref::Dark, true);
}

#[test]
fn text_utils_renders_across_locales_font_sizes_and_widths() {
    i18n::translations().install();
    let capture_dir = std::env::var_os("FEATHERKIT_SCREENSHOTS").map(|_| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
        fs::create_dir_all(&dir).expect("create screenshots dir");
        dir
    });

    let cases = [
        (
            "text_utils_zh_13_light.png",
            1200.0,
            780.0,
            1.5,
            "zh-CN",
            13.0,
            false,
            AppearancePref::Light,
        ),
        (
            "text_utils_zh_15_light.png",
            1360.0,
            780.0,
            1.25,
            "zh-CN",
            15.0,
            false,
            AppearancePref::Light,
        ),
        (
            "text_utils_zh_18_dark.png",
            1200.0,
            780.0,
            1.0,
            "zh-CN",
            18.0,
            false,
            AppearancePref::Dark,
        ),
        (
            "text_utils_en_13_light.png",
            1200.0,
            780.0,
            1.0,
            "en-US",
            13.0,
            false,
            AppearancePref::Light,
        ),
        (
            "text_utils_en_18_compact_dark.png",
            880.0,
            620.0,
            1.0,
            "en-US",
            18.0,
            true,
            AppearancePref::Dark,
        ),
    ];

    for (file, w, h, scale, lang, font_size, compact, pref) in cases {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some(lang.to_owned());
        app.settings_mut().font_size = font_size;
        app.settings_mut().compact = compact;
        app.settings_mut().appearance = pref;
        app.open_tool_with_text(
            ToolId::TextUtils,
            "hello_world_example\nfeatherKit text utils",
        );

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(w, h, scale).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::from(pref));
        ctx.set_keymap(actions::default_keymap());
        let mut now = std::time::Instant::now();
        for _ in 0..5 {
            now += std::time::Duration::from_millis(67);
            ctx.input.time = Some(now);
            ctx.frame(&mut target, &mut app);
        }
        if let Some(dir) = &capture_dir {
            save_snapshot(&target, &dir.join(file));
        }
    }
}

fn save_snapshot(target: &Offscreen, path: &Path) {
    let snap = target.snapshot();
    let mut rgba = Vec::with_capacity(snap.pixels.len() * 4);
    for &px in &snap.pixels {
        rgba.push(((px >> 16) & 0xff) as u8);
        rgba.push(((px >> 8) & 0xff) as u8);
        rgba.push((px & 0xff) as u8);
        rgba.push(255);
    }
    let png_bytes = encode_rgba_png(snap.width, snap.height, &rgba).expect("encode png");
    fs::write(path, png_bytes).expect("write screenshot");
}

#[test]
fn capture_visual_audit_screenshots_if_requested() {
    if std::env::var_os("FEATHERKIT_SCREENSHOTS").is_none() {
        return;
    }

    i18n::translations().install();
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/screenshots");
    fs::create_dir_all(&out_dir).expect("create screenshots dir");

    let capture = |name: &str,
                   w: f32,
                   h: f32,
                   lang: &str,
                   pref: AppearancePref,
                   setup: &dyn Fn(&mut FeatherKit)| {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some(lang.to_owned());
        app.settings_mut().appearance = pref;
        app.settings_mut().smart_detect = true;
        app.settings_mut().favorites = vec![ToolId::JsonFormatter, ToolId::Jwt, ToolId::Color];
        app.settings_mut().recent = vec![ToolId::Base64Text, ToolId::Timestamp, ToolId::Regex];
        setup(&mut app);

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(w, h, 1.0).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::from(pref));
        ctx.set_keymap(actions::default_keymap());
        // Transitions advance by wall-clock time (at most 1/15 s per frame): pace the frames so
        // fades and slides finish before the snapshot.
        for _ in 0..10 {
            ctx.frame(&mut target, &mut app);
            std::thread::sleep(std::time::Duration::from_millis(70));
        }
        save_snapshot(&target, &out_dir.join(name));
    };

    capture(
        "00_welcome_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.settings_mut().welcome_shown = false;
        },
    );

    capture(
        "00_welcome_dark_en.png",
        1200.0,
        780.0,
        "en-US",
        AppearancePref::Dark,
        &|app| {
            app.settings_mut().welcome_shown = false;
        },
    );

    capture(
        "01_home_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.detect_text(r#"{"name":"FeatherKit","tools":33}"#);
            app.set_page(Page::Home);
        },
    );

    capture(
        "02_home_dark_en_collapsed.png",
        1200.0,
        780.0,
        "en-US",
        AppearancePref::Dark,
        &|app| {
            app.settings_mut().sidebar_collapsed = true;
            app.detect_text("eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig");
            app.set_page(Page::Home);
        },
    );

    capture(
        "03_json_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.open_tool_with_text(
                ToolId::JsonFormatter,
                r#"{"app":"FeatherKit","version":"0.2.0","lightweight":true,"features":["CPUI","Offline","Fast"]}"#,
            );
        },
    );

    capture(
        "04_settings_dark_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.open_tool_with_text(ToolId::Base64Text, "FeatherKit");
            app.set_settings_open(true);
        },
    );

    capture(
        "04b_settings_appearance_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.set_settings_section_for_test(1);
            app.set_settings_open(true);
        },
    );

    capture(
        "05_system_frame_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.settings_mut().use_system_titlebar = true;
            app.set_page(Page::Home);
        },
    );

    capture(
        "06_narrow_collapsed_light_zh.png",
        880.0,
        620.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.settings_mut().sidebar_collapsed = true;
            app.open_tool_with_text(
                ToolId::JsonFormatter,
                r#"{"responsive":true,"width":880,"mode":"collapsed"}"#,
            );
        },
    );

    capture(
        "07_home_narrow_dark_zh.png",
        860.0,
        620.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.detect_text(r#"{"name":"FeatherKit","tools":33,"offline":true}"#);
            app.set_page(Page::Home);
        },
    );

    capture(
        "08_home_idle_light_en.png",
        1200.0,
        780.0,
        "en-US",
        AppearancePref::Light,
        &|app| {
            app.set_page(Page::Home);
        },
    );

    capture(
        "10_quick_search_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.open_quick_search();
        },
    );

    capture(
        "11_tabs_dark_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.open_tool_with_text(ToolId::Timestamp, "1700000000");
            app.open_tool_with_text(ToolId::Hash, "FeatherKit");
            app.open_tool_with_text(
                ToolId::Jwt,
                "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.sig",
            );
        },
    );

    // QR template studio: wide two-column layout and narrow stacked layout.
    let seed_qr_library = |app: &mut FeatherKit| {
        app.settings_mut().qr_templates = vec![
            featherkit::settings::SavedQrTemplate {
                name: "产品详情".into(),
                content: "https://shop.example.com/p/{{id}}?ref={{channel}}".into(),
            },
            featherkit::settings::SavedQrTemplate {
                name: "会议签到".into(),
                content: "https://meet.example.com/checkin?code={{code}}".into(),
            },
        ];
        app.settings_mut().qr_history = (0..10)
            .map(|i| featherkit::settings::SavedQrHistory {
                name: format!("https://shop.example.com/p/{i}?ref=app"),
                content: format!("https://shop.example.com/p/{i}?ref=app"),
                template_name: (i % 2 == 0).then(|| "产品详情".to_owned()),
            })
            .collect();
    };
    capture(
        "12_qr_template_wide_light_zh.png",
        1360.0,
        900.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            app.set_page(Page::Tool(TabKey::from(ToolId::QrTemplate)));
            seed_qr_library(app);
        },
    );
    capture(
        "13_qr_template_narrow_dark_zh.png",
        880.0,
        700.0,
        "zh-CN",
        AppearancePref::Dark,
        &|app| {
            app.set_page(Page::Tool(TabKey::from(ToolId::QrTemplate)));
            seed_qr_library(app);
        },
    );

    // Interactive captures: hovered/scrolled sidebar scrollbar and overflowing hovered tabs
    // (driven on a fixed clock so fade/hover animations land cleanly).
    let capture_interactive = |name: &str,
                               w: f32,
                               h: f32,
                               pref: AppearancePref,
                               setup: &dyn Fn(&mut FeatherKit),
                               drive: &dyn Fn(
        &mut Context,
        &mut Offscreen,
        &mut FeatherKit,
        &mut std::time::Instant,
    )| {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some("zh-CN".to_owned());
        app.settings_mut().appearance = pref;
        app.settings_mut().favorites = vec![ToolId::JsonFormatter, ToolId::Jwt, ToolId::Color];
        app.settings_mut().recent = vec![ToolId::Base64Text, ToolId::Timestamp, ToolId::Regex];
        setup(&mut app);

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(w, h, 1.0).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::from(pref));
        ctx.set_keymap(actions::default_keymap());
        let mut now = std::time::Instant::now();
        for _ in 0..4 {
            now += std::time::Duration::from_millis(67);
            ctx.input.time = Some(now);
            ctx.frame(&mut target, &mut app);
        }
        drive(&mut ctx, &mut target, &mut app, &mut now);
        save_snapshot(&target, &out_dir.join(name));
    };

    for (name, pref) in [
        ("12_sidebar_scroll_light_zh.png", AppearancePref::Light),
        ("13_sidebar_scroll_dark_zh.png", AppearancePref::Dark),
    ] {
        capture_interactive(
            name,
            1200.0,
            780.0,
            pref,
            &|app| {
                app.open_tool_with_text(ToolId::Timestamp, "1700000000");
                app.open_tool_with_text(ToolId::Hash, "FeatherKit");
                app.open_tool_with_text(ToolId::JsonFormatter, r#"{"winc":true}"#);
            },
            &|ctx, target, app, now| {
                // Scroll down over the sidebar, then rest pointer in the right scrollbar gutter.
                ctx.input.pointer = Some((120.0, 300.0));
                for _ in 0..2 {
                    *now += std::time::Duration::from_millis(67);
                    ctx.input.time = Some(*now);
                    ctx.frame(target, app);
                }
                ctx.input.scroll = 140.0;
                *now += std::time::Duration::from_millis(67);
                ctx.input.time = Some(*now);
                ctx.frame(target, app);
                // Move into the right 8 px gutter of the 260 px sidebar card (x = 6 + 260 - 4 = 262).
                ctx.input.pointer = Some((262.0, 220.0));
                for _ in 0..5 {
                    *now += std::time::Duration::from_millis(67);
                    ctx.input.time = Some(*now);
                    ctx.frame(target, app);
                }
            },
        );
    }

    for (name, pref) in [
        ("14_tabs_overflow_hover_light_zh.png", AppearancePref::Light),
        ("15_tabs_overflow_hover_dark_zh.png", AppearancePref::Dark),
    ] {
        capture_interactive(
            name,
            1000.0,
            680.0,
            pref,
            &|app| {
                for id in [
                    ToolId::JsonYaml,
                    ToolId::Timestamp,
                    ToolId::Base64Text,
                    ToolId::Url,
                    ToolId::Jwt,
                    ToolId::Hash,
                    ToolId::JsonFormatter,
                    ToolId::Regex,
                ] {
                    app.set_page(Page::Tool(id.into()));
                }
                app.set_page(Page::Tool(TabKey::from(ToolId::Base64Text)));
            },
            &|ctx, target, app, now| {
                // Scroll slightly so both left and right 24 px overflow fades are active, then
                // hover an inactive tab to inspect hover fill, dividers, fades, and close button.
                ctx.input.pointer = Some((460.0, 60.0));
                for _ in 0..2 {
                    *now += std::time::Duration::from_millis(67);
                    ctx.input.time = Some(*now);
                    ctx.frame(target, app);
                }
                ctx.input.scroll = 48.0;
                for _ in 0..5 {
                    *now += std::time::Duration::from_millis(67);
                    ctx.input.time = Some(*now);
                    ctx.frame(target, app);
                }
            },
        );
    }

    for (name, pref) in [
        ("16_tabs_dragging_light_zh.png", AppearancePref::Light),
        ("17_tabs_dragging_dark_zh.png", AppearancePref::Dark),
    ] {
        capture_interactive(
            name,
            1000.0,
            680.0,
            pref,
            &|app| {
                for id in [
                    ToolId::JsonYaml,
                    ToolId::Timestamp,
                    ToolId::Base64Text,
                    ToolId::Url,
                    ToolId::Jwt,
                ] {
                    app.set_page(Page::Tool(id.into()));
                }
                app.set_page(Page::Tool(TabKey::from(ToolId::Timestamp)));
            },
            &|ctx, target, app, now| {
                // Grab the second tab (Timestamp) and lift-drag it halfway over the third tab.
                ctx.input.pointer = Some((500.0, 60.0));
                *now += std::time::Duration::from_millis(67);
                ctx.input.time = Some(*now);
                ctx.frame(target, app);

                ctx.input.pressed = true;
                ctx.input.down = true;
                *now += std::time::Duration::from_millis(67);
                ctx.input.time = Some(*now);
                ctx.frame(target, app);

                ctx.input.pointer = Some((585.0, 60.0));
                *now += std::time::Duration::from_millis(67);
                ctx.input.time = Some(*now);
                ctx.frame(target, app);
            },
        );
    }

    capture(
        "09_settings_updates_light_zh.png",
        1200.0,
        780.0,
        "zh-CN",
        AppearancePref::Light,
        &|app| {
            let release = featherkit_core::update::ReleaseInfo {
                tag_name: "v0.2.0".into(),
                version: featherkit_core::update::Version::parse("0.2.0").unwrap(),
                name: "FeatherKit v0.2.0".into(),
                body: "## 新增\n- 应用内 GitHub Releases 更新检查与校验".into(),
                html_url: featherkit_core::update::GITHUB_LATEST_RELEASE_URL.into(),
                published_at: "2026-12-06T00:00:00Z".into(),
                prerelease: false,
                draft: false,
                assets: vec![featherkit_core::update::ReleaseAsset {
                    name: "FeatherKit-0.2.0-windows-x64-portable.exe".into(),
                    download_url: "https://github.com/Mystic-Stars/FeatherKit/releases/download/v0.2.0/FeatherKit-0.2.0-windows-x64-portable.exe".into(),
                    size: 4_500_000,
                }],
            };
            let plan = featherkit_core::update::select_windows_asset(
                &release,
                featherkit_core::update::InstallKind::Portable,
            );
            app.set_update_state_for_test(featherkit::updater::UpdateState::Available {
                release: Box::new(release),
                plan,
            });
            app.set_settings_section_for_test(4);
            app.set_settings_open(true);
        },
    );

    // `FEATHERKIT_SCREENSHOTS=all` also captures every tool, alternating light and dark.
    if std::env::var("FEATHERKIT_SCREENSHOTS").as_deref() == Ok("all") {
        let tools_dir = out_dir.join("tools");
        fs::create_dir_all(&tools_dir).expect("create tools screenshots dir");
        for (i, meta) in TOOLS.iter().enumerate() {
            let (pref, tag) = if i % 2 == 0 {
                (AppearancePref::Light, "light")
            } else {
                (AppearancePref::Dark, "dark")
            };
            let name = format!("tools/{}_{tag}.png", meta.id.key());
            capture(&name, 1200.0, 780.0, "zh-CN", pref, &|app| {
                app.set_page(Page::Tool(meta.id.into()));
            });
        }
    }
}

#[test]
fn capture_readme_screenshots_if_requested() {
    if std::env::var_os("FEATHERKIT_README_SHOTS").is_none() {
        return;
    }

    i18n::translations().install();
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/screenshots");
    fs::create_dir_all(&out_dir).expect("create assets/screenshots dir");

    let scale: f32 = std::env::var("FEATHERKIT_README_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.5);

    let capture = |name: &str, pref: AppearancePref, setup: &dyn Fn(&mut FeatherKit)| {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some("zh-CN".to_owned());
        app.settings_mut().appearance = pref;
        app.settings_mut().smart_detect = true;
        app.settings_mut().favorites = vec![ToolId::JsonFormatter, ToolId::Jwt, ToolId::Color];
        app.settings_mut().recent = vec![ToolId::Base64Text, ToolId::Timestamp, ToolId::Regex];
        setup(&mut app);

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(1200.0, 780.0, scale).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::from(pref));
        ctx.set_keymap(actions::default_keymap());
        let mut now = std::time::Instant::now();
        for _ in 0..10 {
            now += std::time::Duration::from_millis(67);
            ctx.input.time = Some(now);
            ctx.frame(&mut target, &mut app);
        }
        save_snapshot(&target, &out_dir.join(name));
    };

    for (name, pref) in [
        ("home-light.png", AppearancePref::Light),
        ("home-dark.png", AppearancePref::Dark),
    ] {
        capture(name, pref, &|app| {
            app.detect_text(r#"{"name":"FeatherKit","tools":33}"#);
            app.set_page(Page::Home);
        });
    }

    capture("json-light.png", AppearancePref::Light, &|app| {
        app.set_page(Page::Tool(TabKey::from(ToolId::Timestamp)));
        app.open_tool_with_text(
            ToolId::JsonFormatter,
            r#"{"app":"FeatherKit","version":"0.2.0","ui":"CPUI","offline":true,"themes":["晴昼","宣纸","夜航","远山"]}"#,
        );
    });

    let sample_jwt = featherkit_core::encode::jwt::encode_jwt(
        r#"{"alg":"HS256","typ":"JWT"}"#,
        r#"{"sub":"1234567890","name":"FeatherKit","iat":1735689600,"exp":1893456000}"#,
        featherkit_core::encode::jwt::JwtAlg::Hs256,
        "featherkit-demo-secret",
        false,
    )
    .expect("sample jwt");

    capture("jwt-dark.png", AppearancePref::Dark, &|app| {
        app.set_page(Page::Tool(TabKey::from(ToolId::Timestamp)));
        app.set_page(Page::Tool(TabKey::from(ToolId::Hash)));
        app.open_tool_with_text(ToolId::Jwt, &sample_jwt);
    });

    capture("color-dark.png", AppearancePref::Dark, &|app| {
        app.set_page(Page::Tool(TabKey::from(ToolId::JsonFormatter)));
        app.set_page(Page::Tool(TabKey::from(ToolId::Color)));
    });

    capture("settings-light.png", AppearancePref::Light, &|app| {
        app.detect_text(r#"{"name":"FeatherKit","tools":26}"#);
        app.set_page(Page::Home);
        app.set_settings_section_for_test(1);
        app.set_settings_open(true);
    });
}

#[test]
fn capture_site_screenshots_if_requested() {
    if std::env::var_os("FEATHERKIT_SITE_SHOTS").is_none() {
        return;
    }

    i18n::translations().install();
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/site-shots");
    fs::create_dir_all(&out_dir).expect("create target/site-shots dir");

    for (name, scale) in [("app-home@1x.png", 1.0_f32), ("app-home@2x.png", 2.0_f32)] {
        let mut app = FeatherKit::for_test();
        app.settings_mut().language = Some("zh-CN".to_owned());
        app.settings_mut().appearance = AppearancePref::Light;
        app.settings_mut().smart_detect = true;
        app.settings_mut().favorites = vec![ToolId::JsonFormatter, ToolId::Jwt, ToolId::Color];
        app.settings_mut().recent = vec![ToolId::Base64Text, ToolId::Timestamp, ToolId::Regex];
        app.detect_text(r#"{"name":"FeatherKit","tools":26}"#);
        app.set_page(Page::Home);

        let (light, dark) = theme::build_themes(app.settings());
        let mut target = Offscreen::new(1200.0, 780.0, scale).expect("offscreen");
        let mut ctx = Context::new(Theme::light());
        ctx.set_themes(light, dark);
        ctx.set_appearance(Appearance::Light);
        ctx.set_keymap(actions::default_keymap());
        let mut now = std::time::Instant::now();
        for _ in 0..10 {
            now += std::time::Duration::from_millis(67);
            ctx.input.time = Some(now);
            ctx.frame(&mut target, &mut app);
        }
        save_snapshot(&target, &out_dir.join(name));
    }
}
