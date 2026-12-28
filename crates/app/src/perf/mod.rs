//! Frame work time: how long the CPU and GPU are busy per frame, excluding waits for vsync.

mod gpu_timer;
mod overlay;
mod rolling;

pub use overlay::FrameTimeOverlay;
