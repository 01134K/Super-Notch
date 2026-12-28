//! CPU, GPU, memory and network figures for the stats widget and the drawn
//! notch, sampled only while one of them shows them, or all along when the
//! widget is big enough for graphs, so they have the last minute to show.

use std::{collections::VecDeque, thread, time::Duration};

use serde::Serialize;
use super_notch_macos::stats::{Sampler, Stats};
use tauri::{AppHandle, Emitter};

use super_notch_core::Widget;

use crate::{
    config_store,
    notch::{self, NOTCH_WINDOW},
};

const EVERY: Duration = Duration::from_millis(1500);
/// A minute of samples.
const HISTORY: usize = 40;

#[derive(Serialize, Clone)]
struct Payload {
    cpu: f32,
    gpu: Option<f32>,
    memory_used: u64,
    memory_total: u64,
    net_in: f64,
    net_out: f64,
    /// Oldest first, up to the current figures.
    history: History,
}

#[derive(Serialize, Clone, Default)]
struct History {
    cpu: VecDeque<f32>,
    gpu: VecDeque<f32>,
    memory: VecDeque<f32>,
    net_in: VecDeque<f64>,
    net_out: VecDeque<f64>,
}

impl History {
    fn push(&mut self, s: &Stats) {
        fn add<T>(q: &mut VecDeque<T>, v: T) {
            if q.len() == HISTORY {
                q.pop_front();
            }
            q.push_back(v);
        }
        add(&mut self.cpu, s.cpu);
        if let Some(gpu) = s.gpu {
            add(&mut self.gpu, gpu);
        }
        add(&mut self.memory, if s.memory_total == 0 { 0.0 } else { s.memory_used as f32 / s.memory_total as f32 });
        add(&mut self.net_in, s.net_in);
        add(&mut self.net_out, s.net_out);
    }
}

pub fn start(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let mut sampler: Option<Sampler> = None;
        let mut history = History::default();
        loop {
            thread::sleep(EVERY);
            let config = config_store::current();
            let on_page = notch::is_open() && config.pages.get(notch::tab()).is_some_and(|p| p.widgets.contains(&Widget::Stats));
            let visible = on_page || notch::shows_idle_stats();
            let graphs = config.widget_slots(Widget::Stats).is_some_and(|slots| slots >= 2);
            if !visible && !graphs {
                // Load and throughput are differences; start afresh next time.
                sampler = None;
                history = History::default();
                continue;
            }
            let s = sampler
                .get_or_insert_with(|| {
                    let first = Sampler::default();
                    thread::sleep(Duration::from_millis(400));
                    first
                })
                .read();
            history.push(&s);
            if !visible {
                continue;
            }
            let _ = app.emit_to(
                NOTCH_WINDOW,
                "stats",
                Payload {
                    cpu: s.cpu,
                    gpu: s.gpu,
                    memory_used: s.memory_used,
                    memory_total: s.memory_total,
                    net_in: s.net_in,
                    net_out: s.net_out,
                    history: history.clone(),
                },
            );
        }
    });
}
