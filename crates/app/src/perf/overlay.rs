//! `F12` overlay: rolling p95 of CPU and GPU frame work time against the budget.

use std::io;

use egui::{Align2, Color32, RichText};
use egui_plot::{HLine, Line, Plot, PlotPoints};
use egui_wgpu::wgpu;

use super::gpu_timer::GpuTimer;
use super::rolling::{RollingTimes, WINDOW};

/// One frame at 120 Hz.
const TARGET_MS: f32 = 8.3;

const CPU_COLOR: Color32 = Color32::from_rgb(110, 180, 240);
const GPU_COLOR: Color32 = Color32::from_rgb(235, 170, 80);

pub struct FrameTimeOverlay {
    gpu_timer: GpuTimer,
    cpu: RollingTimes,
    gpu: RollingTimes,
    was_open: bool,
    show_profiler: bool,
}

impl FrameTimeOverlay {
    pub fn new(device: wgpu::Device) -> io::Result<Self> {
        Ok(Self {
            gpu_timer: GpuTimer::new(device)?,
            cpu: RollingTimes::default(),
            gpu: RollingTimes::default(),
            was_open: false,
            show_profiler: false,
        })
    }

    /// Call every frame, after all other drawing. Measures only while open. `previous_cpu_seconds`
    /// is the last frame's update and render time without vsync waits.
    pub fn show(&mut self, ctx: &egui::Context, open: bool, previous_cpu_seconds: Option<f32>) {
        let measured_last_frame = self.was_open;
        self.was_open = open;
        puffin::set_scopes_on(open && self.show_profiler);
        if !open {
            self.cpu.clear();
            self.gpu.clear();
            self.gpu_timer.finished().for_each(drop);
            return;
        }
        puffin::GlobalProfiler::lock().new_frame();
        if measured_last_frame {
            if let Some(seconds) = previous_cpu_seconds {
                self.cpu.push(seconds * 1000.0);
            }
        }
        for duration in self.gpu_timer.finished() {
            self.gpu.push(duration.as_secs_f32() * 1000.0);
        }

        self.window(ctx);
        self.gpu_timer.time_this_frame(ctx);
        // Keep drawing while open, so the numbers describe continuous rendering.
        ctx.request_repaint();
    }

    fn window(&mut self, ctx: &egui::Context) {
        egui::Window::new("Frame work time")
            .title_bar(false)
            .resizable(false)
            // What the panels leave free, so the overlay covers map and not controls.
            .constrain_to(ctx.available_rect())
            .anchor(Align2::LEFT_BOTTOM, [12.0, -12.0])
            .show(ctx, |ui| {
                ui.strong(format!("Frame work time, p95 of last {WINDOW}"));
                reading(ui, "CPU", CPU_COLOR, self.cpu.p95());
                reading(ui, "GPU", GPU_COLOR, self.gpu.p95());
                self.plot(ui);
                if cfg!(debug_assertions) {
                    ui.weak("Debug build: measure with --release");
                }
                ui.checkbox(&mut self.show_profiler, "Profiler");
            });
        if self.show_profiler {
            self.show_profiler = puffin_egui::profiler_window(ctx);
        }
    }

    fn plot(&self, ui: &mut egui::Ui) {
        Plot::new("frame_times")
            .height(80.0)
            .width(260.0)
            .include_x(0.0)
            .include_x(WINDOW as f64)
            .include_y(0.0)
            .include_y(f64::from(TARGET_MS) * 1.5)
            .show_x(false)
            .show_axes([false, true])
            .show_grid(false)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .show(ui, |plot| {
                plot.hline(HLine::new("Target", TARGET_MS).color(Color32::GRAY));
                plot.line(Line::new("CPU", points(&self.cpu)).color(CPU_COLOR));
                plot.line(Line::new("GPU", points(&self.gpu)).color(GPU_COLOR));
            });
    }
}

fn reading(ui: &mut egui::Ui, name: &str, color: Color32, p95: Option<f32>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).color(color).monospace());
        let Some(ms) = p95 else {
            ui.monospace("   – ms");
            return;
        };
        ui.monospace(format!("{ms:>5.2} ms"));
        if ms <= TARGET_MS {
            ui.weak(format!("within {TARGET_MS} ms"));
        } else {
            ui.colored_label(ui.visuals().error_fg_color, format!("over {TARGET_MS} ms"));
        }
    });
}

fn points(times: &RollingTimes) -> PlotPoints<'static> {
    times
        .iter()
        .enumerate()
        .map(|(frame, ms)| [frame as f64, f64::from(ms)])
        .collect()
}
