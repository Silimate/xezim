//! §16.5, §16.14: an assertion whose inputs rest gives the result of its last
//! tick again, without being evaluated.
//!
//! Most assertions of a design read signals that hold their values for many
//! cycles, and every tick starts an attempt that ends in the same tick with
//! the result of the one before. A site keeps that result (`SvaRepeat`) and
//! its next ticks count it again (`sva_repeat_tick`) until something the
//! result was computed from changes, which makes the site stale:
//!
//! * the sampled value of a cell that one of its booleans reads
//!   (`sva_cell_changed`, from the Preponed refresh);
//! * the history of a sampled-value function that one of them reads
//!   (`sva_watch_changed`, §16.9.3), by a sample that is not equal to all
//!   those it holds. A tick at which such a function has taken no sample is
//!   evaluated, and its result is not kept (`sva_sample_missing`);
//! * the gate of a `$past` that another use of the same property shares
//!   (`set_past_gate`): evaluating the assertion gives it its own gate back;
//! * its guard: a tick at which the `disable iff` condition holds is
//!   evaluated (§16.12). The condition is looked at for every tick;
//! * a call that ends attempts or changes what an attempt does: assertion
//!   control (§20.12), coverage control (§40.3), the assertion callbacks of
//!   the VPI (clause 39).
//!
//! A result is kept only if the tick is known to depend on nothing else
//! (`sva_keep_result`): the attempt was alone, started and ended in the tick,
//! as a success; every boolean evaluated in it ran as a program
//! (`pure_code`), which writes nothing and whose reads are on file; the
//! interpreter checks none of these programs any more, so a wrong one is
//! found at the same tick as without repeats; every history the tick reads
//! holds one value throughout; and the site has no pass action. An assertion
//! with match items, several clocks, an abort condition, future samples or
//! end points, and a procedural one, is always evaluated.
//!
//! `XEZIM_SVA_IDLE=0` evaluates every tick. `XEZIM_SVA_IDLE=check` evaluates
//! those that would have been repeated too, and ends the run if one differs
//! from what the site kept in its result, its counts or a value it reads.
//! As `check` evaluates every tick, it does not show what else an evaluation
//! leaves behind for a later one, such as the gate above: for that, compare a
//! run with one under `XEZIM_SVA_IDLE=0`.

use super::*;

/// `XEZIM_SVA_IDLE`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Off,
    On,
    Check,
}

fn mode() -> Mode {
    static MODE: std::sync::OnceLock<Mode> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("XEZIM_SVA_IDLE").as_deref() {
        Ok("0") => Mode::Off,
        Ok("check") => Mode::Check,
        _ => Mode::On,
    })
}

/// The most cells one site is listed under: an array read at a variable
/// index counts with all its elements.
const MAX_CELLS: usize = 4096;

/// What a site keeps of its last tick.
#[derive(Debug, Clone, Default)]
pub(super) struct SvaRepeat {
    /// The result of the last tick, unless the site is stale.
    last: Option<SvaOutcome>,
    /// `SvaReaders::epoch` when `last` was kept.
    epoch: u64,
    reads: SiteReads,
    /// With `XEZIM_SVA_IDLE=check`, the values the site read when `last` was
    /// kept (`sva_read_values`).
    values: Vec<Value>,
}

impl SvaRepeat {
    /// The site is stale.
    pub(super) fn forget(&mut self) {
        self.last = None;
    }
}

/// What the booleans of a site read.
#[derive(Debug, Clone, Default)]
enum SiteReads {
    /// No result was worth keeping yet.
    #[default]
    Unlisted,
    Listed {
        /// For how many of the booleans a program had been built: one that
        /// gets its program later was not evaluated before, and the site is
        /// listed again.
        programs: usize,
        /// The cells, as (first id, count).
        cells: Vec<(usize, usize)>,
        /// The watches of the sampled-value functions.
        watches: Vec<usize>,
        /// Those of them that show a changed operand only by the sample of
        /// the tick's own slot (`sva_sample_missing`).
        by_sample: Vec<usize>,
    },
    /// The site is evaluated at every tick, for this reason.
    Never(&'static str),
}

/// The sites that keep a result, by what they read.
#[derive(Debug, Default)]
pub(super) struct SvaReaders {
    by_cell: HashMap<usize, Vec<usize>>,
    by_watch: HashMap<usize, Vec<usize>>,
    /// Counts the events that make every site stale.
    epoch: u64,
    /// The ticks that repeated a result, for `[PROF] sva_repeat`.
    repeated: u64,
    /// The ticks at which a function had no sample (`sva_sample_missing`).
    unsampled: u64,
}

/// What `XEZIM_SVA_IDLE=check` compares a tick with: the result the site
/// kept, the values it read then, and its counts before the tick.
pub(super) struct Expected {
    result: SvaOutcome,
    values: Vec<Value>,
    counts: [u64; 7],
}

impl Simulator {
    /// The tick of site `i`'s clock when its last result stands: count the
    /// attempt with that result again. False when the tick has to be
    /// evaluated, with nothing done.
    pub(super) fn sva_repeat_tick(&mut self, i: usize) -> bool {
        if self.sva_sample_missing(i) {
            self.sva_readers.unsampled += 1;
            return false;
        }
        let site = &self.sva_sites[i];
        let Some(result) = site.repeat.last else {
            return false;
        };
        if site.repeat.epoch != self.sva_readers.epoch
            || self.vpi_assert_on
            || mode() != Mode::On
            || (site.disable.is_some() && self.sva_site_disabled(i))
        {
            return false;
        }
        let key = self.sva_sites[i].stat_key;
        if !self.assertion_stats.contains_key(&key) {
            return false;
        }
        self.sva_sites[i].tick_time = Some(self.time);
        self.sva_readers.repeated += 1;
        let vacuous = result == SvaOutcome::Vacuous;
        if let Some(ai) = self.sva_inst_tally(i) {
            ai.attempts += 1;
            ai.vacuous += u64::from(vacuous);
        }
        let site = &self.sva_sites[i];
        if !vacuous && self.coverage_control.record(&site.scope, key, true) {
            if let Some(stat) = self.assertion_stats.get_mut(&key) {
                stat.pass_count = stat.pass_count.saturating_add(1);
            }
            self.assert_insts[site.inst].pass += 1;
        }
        true
    }

    /// Site `i` is about to be evaluated and is stale until its result is
    /// kept. Gives what the tick is expected to do when the site would have
    /// repeated its last one and `XEZIM_SVA_IDLE=check` asks for the
    /// comparison (`sva_check_repeat`).
    pub(super) fn sva_forget_result(&mut self, i: usize) -> Option<Expected> {
        let result = self.sva_sites[i].repeat.last.take()?;
        if self.sva_sample_missing(i) {
            return None;
        }
        let repeat = &mut self.sva_sites[i].repeat;
        if mode() != Mode::Check || repeat.epoch != self.sva_readers.epoch || self.vpi_assert_on {
            return None;
        }
        let values = std::mem::take(&mut repeat.values);
        if self.sva_sites[i].disable.is_some() && self.sva_site_disabled(i) {
            return None;
        }
        Some(Expected {
            result,
            values,
            counts: self.sva_counts(i),
        })
    }

    /// `XEZIM_SVA_IDLE=check`: end the run unless the tick of site `i` that
    /// has just been evaluated did what `expected` says.
    pub(super) fn sva_check_repeat(&mut self, i: usize, expected: Expected) {
        self.sva_readers.repeated += 1;
        let mut counts = expected.counts;
        counts[0] += 1;
        if expected.result == SvaOutcome::Vacuous {
            counts[3] += 1;
        } else {
            counts[1] += 1;
            counts[5] += 1;
        }
        let (now, values) = (self.sva_counts(i), self.sva_read_values(i));
        let site = &self.sva_sites[i];
        // Nothing is counted for a scope whose coverage is stopped.
        let stopped = self
            .coverage_control
            .assertion_stopped(&site.scope, site.stat_key);
        if (now != counts && !stopped) || values != expected.values || !site.attempts.is_empty() {
            panic!(
                "XEZIM_SVA_IDLE=check: assertion {i} in `{}` at time {}: expected {:?} again, \
                 counts {counts:?}, got counts {now:?}; {} attempts in flight; values it reads \
                 {:?}, now {values:?}",
                site.scope,
                self.time,
                expected.result,
                site.attempts.len(),
                expected.values,
            );
        }
    }

    /// Whether a function that site `i` reads has taken no sample in this
    /// slot, though it has the clock that ticks now: the clock moved after
    /// the last edge pass of the slot, which takes the samples (a gated clock
    /// that only the assertion waits for). The function goes by its operand's
    /// Preponed value then, which the history does not show: the last result
    /// may not stand, and this tick's may not at the next one, as the operand
    /// can be back at its old value by the next sample.
    fn sva_sample_missing(&self, i: usize) -> bool {
        let SiteReads::Listed { by_sample, .. } = &self.sva_sites[i].repeat.reads else {
            return false;
        };
        let missing = |&w: &usize| self.sampled_watches[w].last_sample_time != Some(self.time);
        by_sample.iter().any(missing)
    }

    /// The counts of site `i`: attempts, passes, failures, vacuous successes
    /// and disabled attempts of its instance, passes and failures of the
    /// statement.
    fn sva_counts(&self, i: usize) -> [u64; 7] {
        let site = &self.sva_sites[i];
        let ai = &self.assert_insts[site.inst];
        let stat = self.assertion_stats.get(&site.stat_key);
        let (pass, fail) = stat.map_or((0, 0), |s| (s.pass_count, s.fail_count));
        [
            ai.attempts,
            ai.pass,
            ai.fail,
            ai.vacuous,
            ai.disabled,
            pass as u64,
            fail as u64,
        ]
    }

    /// The sampled values and the histories that a listed site reads.
    fn sva_read_values(&self, i: usize) -> Vec<Value> {
        let SiteReads::Listed { cells, watches, .. } = &self.sva_sites[i].repeat.reads else {
            return Vec::new();
        };
        let cells = cells.iter().flat_map(|&(first, n)| first..first + n);
        let cells = cells.filter_map(|id| self.sva_preponed.get(&id));
        let hists = watches.iter().flat_map(|&w| &self.sampled_watches[w].hist);
        cells.chain(hists).cloned().collect()
    }

    /// Keep the result of the tick of site `i` that has just been evaluated,
    /// if the next tick gives it again as long as nothing the site reads
    /// changes. `alone`: the tick's attempt was the only one and nothing was
    /// in flight before; `programs`: every boolean evaluated ran as a
    /// program, and the interpreter evaluated none, not to check one either.
    pub(super) fn sva_keep_result(
        &mut self,
        i: usize,
        results: &[SvaOutcome],
        alone: bool,
        programs: bool,
    ) {
        let &[result @ (SvaOutcome::Pass | SvaOutcome::Vacuous)] = results else {
            return;
        };
        // §20.12: with vacuous pass actions turned on, a vacuous success also
        // counts as a pass of the statement, which a repeat does not do.
        if result == SvaOutcome::Vacuous
            && self.assert_ctl_on
            && self.sva_site_ctl(i).pass_action(true)
        {
            return;
        }
        let site = &self.sva_sites[i];
        if !alone
            || !programs
            || !site.attempts.is_empty()
            || (site.disable.is_some() && !site.quiet_disable)
            || mode() == Mode::Off
            || !self.sva_list_reads(i)
            // After the reads are listed, which this looks at.
            || self.sva_sample_missing(i)
            || !self.sva_histories_rest(i)
        {
            return;
        }
        let values = if mode() == Mode::Check {
            self.sva_read_values(i)
        } else {
            Vec::new()
        };
        let epoch = self.sva_readers.epoch;
        let repeat = &mut self.sva_sites[i].repeat;
        repeat.last = Some(result);
        repeat.epoch = epoch;
        repeat.values = values;
    }

    /// Whether every history site `i` reads holds one value throughout, so
    /// that a tick with an equal sample leaves it as it is.
    fn sva_histories_rest(&self, i: usize) -> bool {
        let site = &self.sva_sites[i];
        let SiteReads::Listed { watches, .. } = &site.repeat.reads else {
            return false;
        };
        watches.iter().all(|&w| self.sampled_watches[w].rests())
    }

    /// Bring the lists of what site `i` reads up to date with the programs
    /// of its booleans. False when the site is one to evaluate at every tick.
    fn sva_list_reads(&mut self, i: usize) -> bool {
        let site = &self.sva_sites[i];
        let node = site.node.clone();
        let mut codes = Vec::new();
        let known = match &site.repeat.reads {
            SiteReads::Never(_) => return false,
            SiteReads::Listed { programs, .. } => Some(*programs),
            SiteReads::Unlisted => None,
        };
        let form = site.procedural
            || site.by_sample
            || site.async_abort
            || site.kind == 3
            || !site.sub_clocks.is_empty()
            || !site.seq_reads.is_empty()
            || site.seq_endpoint.is_some()
            || site.future.is_some();
        let reads = if site.pass_action.is_some() {
            Err("pass_action")
        } else if form || !node_codes(&node, &mut codes) {
            Err("form")
        } else if codes.iter().any(|c| c.turned_off()) {
            // What a program found wrong reads says nothing.
            Err("audit_off")
        } else {
            let built = codes.iter().filter(|c| c.built()).count();
            if known == Some(built) {
                return true;
            }
            let programs: Vec<_> = codes.iter().filter_map(|c| c.program()).collect();
            self.sva_program_reads(i, &programs, built)
        };
        let (reads, ok) = match reads {
            Ok(reads) => (reads, true),
            Err(why) => (SiteReads::Never(why), false),
        };
        if let SiteReads::Listed { cells, watches, .. } = &reads {
            for id in cells.iter().flat_map(|&(first, n)| first..first + n) {
                add_reader(&mut self.sva_readers.by_cell, id, i);
            }
            for &w in watches {
                add_reader(&mut self.sva_readers.by_watch, w, i);
            }
        }
        self.sva_sites[i].repeat.reads = reads;
        ok
    }

    /// The cells and the watches that `programs`, the ones of site `i`'s
    /// booleans, read; `built` counts those that a check has turned off too.
    /// Err when a change of one could go unnoticed: a cell
    /// that the site does not sample, a function's operand that nobody
    /// samples in Preponed, or another site's function.
    fn sva_program_reads(
        &self,
        i: usize,
        programs: &[&pure_code::PureProg],
        built: usize,
    ) -> Result<SiteReads, &'static str> {
        let site = &self.sva_sites[i];
        let (mut cells, mut watches) = (Vec::new(), Vec::new());
        let mut by_sample = Vec::new();
        for prog in programs {
            prog.reads(&mut cells, &mut watches);
        }
        let fixed = &site.sampled_ids[..site.fixed.min(site.sampled_ids.len())];
        for &(first, n) in &cells {
            let sampled = (first..first + n).all(|id| fixed.contains(&id));
            // An element picked by a variable index: the refresh takes the
            // one that the index names (`sva_sel_cells`).
            let picked = |s: &(Expression, Option<(usize, i64, i64)>)| {
                s.1.is_none_or(|(f, lo, hi)| f <= first && first + n <= f + (hi - lo + 1) as usize)
            };
            if !sampled && !(n > 1 && site.sels.iter().any(picked)) {
                return Err("unsampled_cell");
            }
        }
        for &(w, current) in &watches {
            // A function with the assertion's own clock and no gate shows a
            // changed operand in its history, once it has taken the sample of
            // the tick (§16.5.1; `sva_sample_missing`). At a tick where
            // another one takes none, it goes by its operand's Preponed
            // value. `$past` reads the history alone.
            let watch = &self.sampled_watches[w];
            let own = watch.site == Some(i)
                && watch.gate.is_none()
                && watch.clock_events.iter().all(|e| e.event.iff.is_none());
            if current && own {
                by_sample.push(w);
            } else if current {
                let sampled = |id: &usize| {
                    self.sva_preponed.contains_key(id) && *id < self.signal_table.len()
                };
                let id = watch.sig_id.filter(sampled);
                cells.push((id.ok_or("unsampled_operand")?, 1));
            }
        }
        let mut watches: Vec<usize> = watches.into_iter().map(|w| w.0).collect();
        watches.sort_unstable();
        watches.dedup();
        by_sample.sort_unstable();
        by_sample.dedup();
        cells.sort_unstable();
        cells.dedup();
        if cells.iter().map(|c| c.1).sum::<usize>() > MAX_CELLS {
            return Err("large_array");
        }
        Ok(SiteReads::Listed {
            programs: built,
            cells,
            watches,
            by_sample,
        })
    }

    /// The Preponed value of cell `id` has changed: the sites that read it
    /// are stale.
    pub(super) fn sva_cell_changed(&mut self, id: usize) {
        if let Some(sites) = self.sva_readers.by_cell.get(&id) {
            for &i in sites {
                self.sva_sites[i].repeat.forget();
            }
        }
    }

    /// A sample has changed the history of watch `w`, or an evaluation its
    /// gate: the sites that read it are stale.
    pub(super) fn sva_watch_changed(&mut self, w: usize) {
        if let Some(sites) = self.sva_readers.by_watch.get(&w) {
            for &i in sites {
                self.sva_sites[i].repeat.forget();
            }
        }
    }

    /// Make every site stale.
    pub(super) fn sva_all_stale(&mut self) {
        self.sva_readers.epoch += 1;
    }

    /// `[PROF] sva_repeat`: the ticks that repeated a result, the sites that
    /// can keep one, the ticks evaluated for want of a sample
    /// (`sva_sample_missing`), and the other sites by reason.
    pub(super) fn sva_repeat_report(&self) {
        let mut why: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut listed = 0;
        for site in &self.sva_sites {
            let reason = match &site.repeat.reads {
                SiteReads::Listed { .. } => {
                    listed += 1;
                    continue;
                }
                SiteReads::Never(why) => why,
                SiteReads::Unlisted => {
                    let mut codes = Vec::new();
                    if site.disable.is_some() && !site.quiet_disable {
                        "guard"
                    } else if !node_codes(&site.node, &mut codes) {
                        "form"
                    } else if codes.iter().any(|c| c.refused()) {
                        "interpreted_boolean"
                    } else {
                        "no_result_to_keep"
                    }
                }
            };
            *why.entry(reason).or_default() += 1;
        }
        chatter!(
            "[PROF] sva_repeat ticks={} sites={} can_repeat={listed} unsampled={}",
            self.sva_readers.repeated,
            self.sva_sites.len(),
            self.sva_readers.unsampled
        );
        for (why, n) in why {
            chatter!("[PROF] sva_repeat_never reason={why} sites={n}");
        }
    }
}

/// Add site `i` to the readers of `id`.
fn add_reader(readers: &mut HashMap<usize, Vec<usize>>, id: usize, i: usize) {
    let sites = readers.entry(id).or_default();
    if !sites.contains(&i) {
        sites.push(i);
    }
}

/// Add the code of every boolean of `node` to `out`. False when an attempt
/// evaluates anything else: a match item, an end point, another clock's
/// step, or a condition that has no program.
fn node_codes<'a>(node: &'a SvaNode, out: &mut Vec<&'a pure_code::PureCode>) -> bool {
    match node {
        SvaNode::Seq(nfa, _) => nfa_codes(nfa, out),
        SvaNode::Not(a) => node_codes(a, out),
        SvaNode::Impl { ante, cons, .. } | SvaNode::Followed { ante, cons, .. } => {
            nfa_codes(ante, out) && node_codes(cons, out)
        }
        SvaNode::And(a, b) | SvaNode::Or(a, b) | SvaNode::Iff(a, b) | SvaNode::Implies(a, b) => {
            node_codes(a, out) && node_codes(b, out)
        }
        SvaNode::Until { .. }
        | SvaNode::Eventually(_)
        | SvaNode::Always(_)
        | SvaNode::EventuallyProp(_)
        | SvaNode::AlwaysProp(_)
        | SvaNode::Abort { .. } => false,
    }
}

/// `node_codes` for a sequence.
fn nfa_codes<'a>(nfa: &'a SvaNfa, out: &mut Vec<&'a pure_code::PureCode>) -> bool {
    nfa.states.iter().flatten().all(|edge| match edge {
        SvaEdge::Eps(_) | SvaEdge::Tick(_) => true,
        SvaEdge::Check(_, _, code) => {
            out.push(code);
            true
        }
        SvaEdge::Sub(sub, _) => match &**sub {
            SvaCompound::And(a, b)
            | SvaCompound::Intersect(a, b)
            | SvaCompound::Until { left: a, right: b } => nfa_codes(a, out) && nfa_codes(b, out),
            SvaCompound::FirstMatch(a) | SvaCompound::Repeat(a, ..) => nfa_codes(a, out),
            SvaCompound::Delay(..) => true,
            SvaCompound::Throughout(..) => false,
        },
        SvaEdge::Assign(..) | SvaEdge::Sync(_) | SvaEdge::Endpoint { .. } => false,
    })
}
