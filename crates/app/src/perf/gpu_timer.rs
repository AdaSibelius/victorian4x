//! Measures how long the GPU takes to finish each frame.
//!
//! eframe owns the render pass and Apple GPUs cannot write timestamps inside one, so this times
//! from the end of pass encoding to the GPU reporting the frame complete. That includes submit
//! overhead and up to one polling interval, so readings err on the slow side.

use std::io;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use egui_wgpu::{wgpu, CallbackResources, CallbackTrait};

/// How often the timer thread asks the GPU whether a frame is done.
const POLL_INTERVAL: Duration = Duration::from_micros(100);

pub struct GpuTimer {
    frames: Option<Sender<Receiver<Duration>>>,
    finished: Receiver<Duration>,
    thread: Option<JoinHandle<()>>,
}

impl GpuTimer {
    pub fn new(device: wgpu::Device) -> io::Result<Self> {
        let (frames, pending) = crossbeam_channel::unbounded();
        let (report, finished) = crossbeam_channel::unbounded();
        let thread = thread::Builder::new()
            .name("gpu-timer".to_owned())
            .spawn(move || time_frames(&device, &pending, &report))?;
        Ok(Self {
            frames: Some(frames),
            finished,
            thread: Some(thread),
        })
    }

    /// Time the frame being built. Call once per frame, after all other drawing.
    pub fn time_this_frame(&self, ctx: &egui::Context) {
        let Some(frames) = &self.frames else {
            return;
        };
        let (done, wait) = crossbeam_channel::bounded(1);
        if frames.send(wait).is_ok() {
            // The last layer is encoded last. egui skips callbacks with an empty rect.
            let layer = egui::LayerId::new(egui::Order::Debug, egui::Id::new("gpu_timer"));
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1.0, 1.0));
            let marker = egui_wgpu::Callback::new_paint_callback(rect, FrameMarker { done });
            ctx.layer_painter(layer).add(marker);
        }
    }

    /// GPU times of frames that finished since the last call, oldest first.
    pub fn finished(&self) -> impl Iterator<Item = Duration> + '_ {
        self.finished.try_iter()
    }
}

impl Drop for GpuTimer {
    fn drop(&mut self) {
        self.frames = None;
        if let Some(thread) = self.thread.take() {
            // A panic was already printed by the thread; dropping has no one to tell.
            let _ = thread.join();
        }
    }
}

fn time_frames(
    device: &wgpu::Device,
    frames: &Receiver<Receiver<Duration>>,
    report: &Sender<Duration>,
) {
    for frame in frames {
        loop {
            match frame.recv_timeout(POLL_INTERVAL) {
                Ok(duration) => {
                    if report.send(duration).is_err() {
                        return;
                    }
                    break;
                }
                // The frame was never submitted, for example because the window was hidden.
                Err(RecvTimeoutError::Disconnected) => break,
                // Polling runs the completion callbacks of finished frames.
                Err(RecvTimeoutError::Timeout) => {
                    if device.poll(wgpu::PollType::Poll).is_err() {
                        break;
                    }
                }
            }
        }
    }
}

/// Draws nothing; hooks the completion of the command buffer it is encoded into.
struct FrameMarker {
    done: Sender<Duration>,
}

impl CallbackTrait for FrameMarker {
    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        _resources: &CallbackResources,
    ) {
        let done = self.done.clone();
        let encoded = Instant::now();
        render_pass.on_submitted_work_done(move || {
            // The receiver is gone only when the app is closing.
            let _ = done.send(encoded.elapsed());
        });
    }
}
