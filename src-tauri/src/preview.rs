use crate::render::{build_player, RenderParams};
use anyhow::Result;
use macroquad::prelude::*;
use prpr::{
    config::Mods,
    fs,
    scene::{show_error, GameMode, LoadingScene, NextScene, Scene},
    time::TimeManager,
    ui::{FontArc, TextPainter, Ui},
    Main,
};
use std::{collections::VecDeque, io::BufRead, time::Instant};
struct BaseScene(Option<NextScene>, bool);
impl Scene for BaseScene {
    fn on_result(&mut self, _tm: &mut TimeManager, result: Box<dyn std::any::Any>) -> Result<()> {
        show_error(
            result
                .downcast::<anyhow::Error>()
                .unwrap()
                .context("loading failed"),
        );
        self.1 = true;
        Ok(())
    }
    fn enter(&mut self, _tm: &mut TimeManager, _target: Option<RenderTarget>) -> Result<()> {
        if self.0.is_none() && !self.1 {
            self.0 = Some(NextScene::Exit);
        }
        Ok(())
    }
    fn update(&mut self, _tm: &mut TimeManager) -> Result<()> {
        Ok(())
    }
    fn render(
        &mut self,
        _tm: &mut TimeManager,
        _ui: &mut Ui,
        _target: Option<RenderTarget>,
    ) -> Result<()> {
        Ok(())
    }
    fn next_scene(&mut self, _tm: &mut TimeManager) -> prpr::scene::NextScene {
        self.0.take().unwrap_or_default()
    }
}

pub async fn main() -> Result<()> {
    #[cfg(feature = "tracy")]
    tracy_client::set_thread_name!("Preview main");

    set_pc_assets_folder(&std::env::args().nth(2).unwrap());

    let mut stdin = std::io::stdin().lock();
    let stdin = &mut stdin;

    let mut line = String::new();
    stdin.read_line(&mut line)?;
    let params: RenderParams = serde_json::from_str(line.trim())?;

    let fs = fs::fs_from_file(&params.path)?;
    let info = params.info;
    let mut config = params.config.to_config();
    config.mods = if config.autoplay.unwrap_or(false) {
        config.mods | Mods::AUTOPLAY
    } else {
        config.mods & !Mods::AUTOPLAY
    };

    let font = FontArc::try_from_vec(load_file("font.ttf").await?)?;
    let mut painter = TextPainter::new(font);

    let player = build_player(&params.config).await?;

    let ctm = TimeManager::from_config(&config); // strange variable name...
    let config_ref = &config;
    let mut main = Main::new(
        Box::new(BaseScene(
            Some(NextScene::Overlay(Box::new(
                LoadingScene::new(
                    GameMode::Normal,
                    info,
                    config_ref.clone(),
                    fs,
                    Some(player),
                    None,
                    None,
                )
                .await?,
            ))),
            false,
        )),
        ctm,
        None,
    )
    .await?;
    let mut is_fullscreen = false;
    let started = Instant::now();
    let duration = std::env::var("PRPR_PREVIEW_SECONDS")
        .ok()
        .and_then(|it| it.parse::<f64>().ok());
    let warmup = std::env::var("PRPR_PREVIEW_WARMUP")
        .ok()
        .and_then(|it| it.parse::<f64>().ok())
        .unwrap_or(5.0);
    let mut report_time = started;
    let mut frame_times = VecDeque::with_capacity(100);
    let mut frame_sum = 0.0;
    let mut measured = Vec::new();
    #[cfg(feature = "tracy")]
    let mut tracy_registered = false;
    loop {
        #[cfg(feature = "tracy")]
        {
            let connected = tracy_client::Client::is_connected();
            if connected && !tracy_registered {
                rayon::broadcast(|context| {
                    miniquad::tracy::register_thread(&format!("rayon-global-{}", context.index()))
                });
                tracy_registered = true;
            } else if !connected {
                tracy_registered = false;
            }
        }
        let frame_start = Instant::now();
        if is_key_pressed(KeyCode::F11) {
            is_fullscreen = !is_fullscreen;
            set_fullscreen(is_fullscreen);
        }
        {
            #[cfg(feature = "tracy")]
            let _span = miniquad::tracy::span_with_callstack(miniquad::tracy::span_location!(
                "Preview::update"
            ));
            main.update()?;
        }
        let updated = Instant::now();
        {
            #[cfg(feature = "tracy")]
            let _span = miniquad::tracy::span_with_callstack(miniquad::tracy::span_location!(
                "Preview::render"
            ));
            main.render(&mut painter)?;
        }
        let rendered = Instant::now();
        if main.should_exit() {
            break;
        }
        // Tracy zones must end before yielding: macroquad closes the enclosing
        // user-code zone between polls. Backend zones measure submit/wait work.
        next_frame().await;
        #[cfg(feature = "tracy")]
        tracy_client::frame_mark();
        let now = Instant::now();
        let update = (updated - frame_start).as_secs_f64();
        let render = (rendered - updated).as_secs_f64();
        let frame = (now - frame_start).as_secs_f64();
        let sample = (update, render, frame);
        if frame_times.len() == 100 {
            let old: (f64, f64, f64) = frame_times.pop_front().unwrap();
            frame_sum -= old.0 + old.1;
        }
        frame_times.push_back(sample);
        frame_sum += update + render;
        let elapsed = (now - started).as_secs_f64();
        if elapsed >= warmup && duration.is_some() {
            measured.push(sample);
        }
        if (now - report_time).as_secs_f64() >= 1.0 {
            let count = frame_times.len() as f64;
            let update = frame_times.iter().map(|it| it.0).sum::<f64>() / count;
            let render = frame_times.iter().map(|it| it.1).sum::<f64>() / count;
            let frame = frame_times.iter().map(|it| it.2).sum::<f64>() / count;
            eprintln!(
                "cpu_fps={:.1} | frame_fps={:.1} | update_us={:.1} | render_us={:.1}",
                count / frame_sum,
                1.0 / frame,
                update * 1e6,
                render * 1e6
            );
            report_time = now;
        }
        if duration.is_some_and(|it| elapsed >= warmup + it) {
            break;
        }
    }

    if !measured.is_empty() {
        let count = measured.len() as f64;
        let update = measured.iter().map(|it| it.0).sum::<f64>() / count;
        let render = measured.iter().map(|it| it.1).sum::<f64>() / count;
        let frame = measured.iter().map(|it| it.2).sum::<f64>() / count;
        let mut cpu: Vec<_> = measured.iter().map(|it| it.0 + it.1).collect();
        cpu.sort_by(f64::total_cmp);
        let p95 = cpu[((cpu.len() - 1) as f64 * 0.95) as usize];
        eprintln!("preview summary samples={} cpu_fps={:.1} frame_fps={:.1} update_us={:.1} render_us={:.1} cpu_p95_us={:.1}", measured.len(), 1.0 / (update + render), 1.0 / frame, update * 1e6, render * 1e6, p95 * 1e6);
    }

    Ok(())
}
