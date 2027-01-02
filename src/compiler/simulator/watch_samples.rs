//! §16.5.1, §16.9.3: the samples of the sampled-value functions' watches
//! (`SampledWatch`): which watches a clock edge concerns, and the Preponed
//! values their operands and gates are evaluated with.
//!
//! A sample holds the values from the start of the time slot, however late in
//! the slot the watch's clock moves. The edge baseline (`prev_val`,
//! `prev_wide`) holds these at the slot's first edge pass and moves on with
//! the later deltas. `SlotSamples` keeps the first value of each cell whose
//! baseline moves within the slot, so that nothing has to be copied for a
//! watch whose clock does not move.

use super::*;

/// The Preponed values of this slot that the edge baseline holds no longer.
#[derive(Default)]
pub(super) struct SlotSamples {
    /// The slot whose first edge pass has run: until then the baseline of
    /// every cell is its Preponed value.
    time: Option<u64>,
    /// By cell, the baseline it had at that pass, if it had another one since.
    kept: HashMap<usize, Value>,
}

/// The sampled watches by what an edge pass looks for. Built from
/// `sampled_watches`, which only ever grows.
#[derive(Default)]
pub(super) struct WatchLists {
    /// How many watches the lists below cover.
    listed: usize,
    /// The watches clocked by an edge of one signal, by signal and edge.
    by_clock: Vec<(usize, EdgeKind, Vec<usize>)>,
    /// The watches clocked by an event expression
    /// (`SampledWatch::clock_events`), which is evaluated at every pass.
    by_events: Vec<usize>,
    /// The watches whose operand reads `triggered`.
    triggered: Vec<usize>,
    /// The watches of an action block, whose gate is evaluated there.
    action_gated: Vec<usize>,
}

impl Simulator {
    /// Bring `watch_lists` up to date with the watches made since. A watch
    /// without a clock (`clk_id` is `usize::MAX` and it has no event
    /// expression) never samples and is in no clock list.
    fn list_watches(&mut self) {
        let first = self.watch_lists.listed;
        for i in first..self.sampled_watches.len() {
            let w = &self.sampled_watches[i];
            let lists = &mut self.watch_lists;
            if !w.clock_events.is_empty() {
                lists.by_events.push(i);
            } else if w.clk_id != usize::MAX {
                let clock = (w.clk_id, w.edge);
                match lists.by_clock.iter_mut().find(|c| (c.0, c.1) == clock) {
                    Some((.., watches)) => watches.push(i),
                    None => lists.by_clock.push((clock.0, clock.1, vec![i])),
                }
            }
            if Self::sampled_reads_triggered(&w.expr) {
                lists.triggered.push(i);
            }
            if w.action_gate {
                lists.action_gated.push(i);
            }
        }
        self.watch_lists.listed = self.sampled_watches.len();
    }

    /// The baseline of cell `id` when it is not its Preponed value: its
    /// default sampled value in time slot 0 (`slot_preponed`), or the value
    /// kept since the baseline moved. None when the baseline holds it.
    fn kept_sample(&self, id: usize) -> Option<&Value> {
        if self.time == 0
            && let Some(v) = self.sampled_defaults.get(&id)
        {
            return Some(v);
        }
        if self.slot_samples.time != Some(self.time) {
            return None;
        }
        self.slot_samples.kept.get(&id)
    }

    /// §16.5.1: the Preponed value of cell `id` in this slot, at any point of
    /// the slot. `id` is a cell that a watch samples.
    pub(super) fn watch_preponed(&self, id: usize) -> Value {
        match self.kept_sample(id) {
            Some(v) => v.clone(),
            None => self.preponed_value_of(id),
        }
    }

    /// Whether the edge baseline of cell `id` equals its value now, so that a
    /// snapshot would not change it.
    fn baseline_is_current(&self, id: usize) -> bool {
        let width = self.signal_widths[id];
        if width > 64 {
            *Self::wide_edge_baseline(&self.prev_wide, id, width) == self.signal_table[id]
        } else {
            self.signal_table[id].raw_bits_fast() == (self.prev_val[id], self.prev_xz[id])
        }
    }

    /// Keep the Preponed value of cell `id`, whose baseline is about to move
    /// after this slot's first edge pass, unless it moved before.
    pub(super) fn keep_slot_sample(&mut self, id: usize) {
        if self.slot_samples.time == Some(self.time) && !self.slot_samples.kept.contains_key(&id) {
            let v = self.preponed_value_of(id);
            self.slot_samples.kept.insert(id, v);
            self.watch_counts[1] += 1;
        }
    }

    /// `keep_slot_sample` for every cell of a watch that the snapshot about
    /// to be taken gives another baseline. `preponed_ids` has them all.
    pub(super) fn keep_slot_samples(&mut self) {
        if self.slot_samples.time != Some(self.time) {
            return;
        }
        for k in 0..self.preponed_ids.len() {
            let id = self.preponed_ids[k];
            if !self.baseline_is_current(id) {
                self.keep_slot_sample(id);
            }
        }
    }

    /// Put the Preponed value of every cell that watch `i` reads into the
    /// signal table, to evaluate its operand or gate. Gives the values this
    /// replaced, for `leave_samples`; a cell that holds its Preponed value
    /// already is not among them.
    pub(super) fn enter_samples(&mut self, i: usize) -> Vec<(usize, Value)> {
        let ids = std::mem::take(&mut self.sampled_watches[i].sample_ids);
        let mut replaced = Vec::new();
        for &id in &ids {
            let v = self.watch_preponed(id);
            let cell = &mut self.signal_table[id];
            if *cell != v {
                replaced.push((id, std::mem::replace(cell, v)));
            }
        }
        self.watch_counts[1] += ids.len() as u64;
        self.sampled_watches[i].sample_ids = ids;
        replaced
    }

    /// Give the cells back the values that `enter_samples` replaced.
    pub(super) fn leave_samples(&mut self, replaced: Vec<(usize, Value)>) {
        for (id, v) in replaced {
            self.signal_table[id] = v;
        }
    }

    /// Advance each sampled watch whose clock edged this delta: push the
    /// PREPONED sample of the operand onto its history. In the order of the
    /// watches, since an operand can call a function that prints.
    pub(super) fn tick_sampled_watches(&mut self) {
        if self.slot_samples.time != Some(self.time) {
            self.slot_samples.time = Some(self.time);
            self.slot_samples.kept.clear();
        }
        self.list_watches();
        let mut due = Vec::new();
        for (clock, edge, watches) in &self.watch_lists.by_clock {
            if self.check_edge_id(*clock, *edge) {
                due.extend_from_slice(watches);
            }
        }
        // A few ascending runs, which a merging sort takes as they are.
        due.sort();
        let by_events = std::mem::take(&mut self.watch_lists.by_events);
        let mut due = due.into_iter().peekable();
        for &e in &by_events {
            while let Some(i) = due.next_if(|&i| i < e) {
                self.sample_watch(i);
            }
            let mut events = std::mem::take(&mut self.sampled_watches[e].clock_events);
            let fired = self.sva_events_fired(&mut events);
            self.sampled_watches[e].clock_events = events;
            if fired {
                self.sample_watch(e);
            }
        }
        for i in due {
            self.sample_watch(i);
        }
        self.watch_lists.by_events = by_events;
    }

    /// Run `f`, which evaluates the operand or the gate of watch `i`, where
    /// the call itself is evaluated: in its scope, and for the assertion that
    /// clocks it. A sampled-value call inside (`$past(m[$past(i)])`) finds its
    /// clock and its history by these (§16.9.3).
    pub(super) fn in_watch_context<T>(&mut self, i: usize, f: impl FnOnce(&mut Self) -> T) -> T {
        let w = &mut self.sampled_watches[i];
        let (site, scope) = (w.site, w.scope.take());
        let prev_site = std::mem::replace(&mut self.active_sva_site, site);
        let prev_scope = self.activation_scope.replace(scope);
        let result = f(self);
        self.active_sva_site = prev_site;
        self.sampled_watches[i].scope = self.activation_scope.replace(prev_scope);
        result
    }

    /// Take the sample of watch `i`, whose clock has edged, where the guard of
    /// that clock holds (§9.4.2.3).
    fn sample_watch(&mut self, i: usize) {
        if let Some(guard) = self.sampled_watches[i].clock_guard.clone()
            && !self.eval_expr(&guard).is_true()
        {
            return;
        }
        self.watch_counts[0] += 1;
        let replaced = self.enter_samples(i);
        let gated = self.sampled_watches[i].gate.is_some();
        let deferred_gate = self.sampled_watches[i].action_gate && gated;
        let sample = self.in_watch_context(i, |sim| {
            let qualifies = deferred_gate || !gated || sim.watch_sample(i, true).is_true();
            qualifies.then(|| sim.watch_sample(i, false))
        });
        self.leave_samples(replaced);
        let Some(sample) = sample else {
            return;
        };
        if deferred_gate {
            self.sampled_watches[i].pending_sample = Some((self.time, sample));
        } else {
            self.push_watch_sample(i, self.time, sample);
        }
    }

    /// Add the sample of watch `i` taken at `time` to its history.
    fn push_watch_sample(&mut self, i: usize, time: u64, sample: Value) {
        if self.sampled_watches[i].push_sample(time, sample) {
            self.sva_watch_changed(i);
        }
    }

    /// §16.9.3 / §16.14.1: the operand is sampled in Preponed, but an
    /// action block's unsampled gate is evaluated after NBA, before actions.
    pub(super) fn finish_action_sampled_watches(&mut self) {
        for k in 0..self.watch_lists.action_gated.len() {
            let i = self.watch_lists.action_gated[k];
            let Some((time, sample)) = self.sampled_watches[i].pending_sample.take() else {
                continue;
            };
            let gate = self.sampled_watches[i].gate.clone();
            let open = |g: &Expression| self.in_watch_context(i, |sim| sim.eval_expr(g).is_true());
            if gate.as_ref().is_none_or(open) {
                self.push_watch_sample(i, time, sample);
            }
        }
    }

    /// §16.13.6: correct this slot's sample of every watch whose operand
    /// reads `triggered`, now that the end-point sites have ticked. The
    /// operand's other signals keep their Preponed values.
    pub(super) fn refresh_triggered_samples(&mut self) {
        for k in 0..self.watch_lists.triggered.len() {
            let i = self.watch_lists.triggered[k];
            let w = &self.sampled_watches[i];
            if w.last_sample_time != Some(self.time) || w.hist.is_empty() {
                continue;
            }
            let e = w.expr.clone();
            let replaced = self.enter_samples(i);
            let sample = self.in_watch_context(i, |sim| sim.eval_expr(&e));
            self.leave_samples(replaced);
            let w = &mut self.sampled_watches[i];
            if w.hist[0] != sample {
                w.hist[0] = sample;
                w.same = 1;
                self.sva_watch_changed(i);
            }
        }
    }
}

impl SampledWatch {
    /// Add the sample taken at `time` to the history, which keeps `depth`
    /// samples before it. Gives whether a reader can tell: not if the sample
    /// equals all those the history held, which is the same as before then.
    fn push_sample(&mut self, time: u64, sample: Value) -> bool {
        let equal = self.hist.front() == Some(&sample);
        self.same = if equal { self.same + 1 } else { 1 };
        self.last_sample_time = Some(time);
        self.hist.push_front(sample);
        while self.hist.len() > self.depth + 1 {
            self.hist.pop_back();
        }
        self.same <= self.depth + 1
    }

    /// Whether the history is full and holds one value throughout: a tick
    /// with an equal sample leaves it as it is, and a reader gets that value
    /// whether or not the function has sampled at the current tick.
    pub(super) fn rests(&self) -> bool {
        self.hist.len() == self.depth + 1 && self.same > self.depth
    }
}
