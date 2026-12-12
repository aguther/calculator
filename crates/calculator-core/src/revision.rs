use super::*;

impl Calculator {
    /// Replace or remove a value and rebuild dependent subtotal boundaries atomically.
    pub fn revise(&mut self, index: usize, input: Option<&str>) -> bool {
        let mut next = self.state().clone();
        let Some(Step::Value { value, scalar, op }) = next.steps.get_mut(index) else {
            return false;
        };
        if let Some(raw) = input {
            let raw = raw.trim().replace('−', "-").replace(',', ".");
            let digits = raw.strip_prefix('-').unwrap_or(&raw);
            if raw.len() > ENTRY_LIMIT || !digits.bytes().any(|b| b.is_ascii_digit()) {
                return false;
            }
            *value = if self.mode == Mode::Time && !*scalar {
                let parts: Vec<_> = digits.split(':').collect();
                if parts.len() > 3
                    || parts[0].len() > 9
                    || parts.iter().any(|v| !v.bytes().all(|b| b.is_ascii_digit()))
                    || parts.iter().skip(1).any(|v| v.is_empty() || v.len() > 2)
                {
                    return false;
                }
                parse_time(&raw)
            } else {
                let Ok(v) = raw.parse::<f64>() else {
                    return false;
                };
                if !v.is_finite() {
                    return false;
                }
                v
            };
        } else {
            let first = op.is_none();
            next.steps.remove(index);
            if first {
                match next.steps.get_mut(index) {
                    Some(Step::Value { op, .. } | Step::Open(op)) => *op = None,
                    Some(Step::Close) => return false,
                    Some(Step::Sum(_)) => {
                        next.steps.remove(index);
                        if let Some(Step::Value { op, .. } | Step::Open(op)) =
                            next.steps.get_mut(index)
                        {
                            *op = None;
                        }
                    }
                    None => {}
                }
            }
        }
        // A time multiplier cannot become a duration by deleting its left operand.
        if self.mode == Mode::Time
            && matches!(
                next.steps.get(index),
                Some(Step::Value {
                    scalar: true,
                    op: None,
                    ..
                })
            )
        {
            return false;
        }
        if next.steps.is_empty() {
            next.pending = None;
        }
        for i in index..next.steps.len() {
            if matches!(next.steps[i], Step::Sum(_)) {
                let v = evaluate(&next.steps[..i]);
                if !v.is_finite() {
                    return false;
                }
                next.steps[i] = Step::Sum(v);
            }
        }
        if next.result {
            if let Some(Step::Sum(v)) = next.steps.last() {
                next.entry = entry_from_value(*v, self.mode);
            } else {
                next.result = false;
                next.entry.clear();
            }
        }
        if next.entry.len() > ENTRY_LIMIT
            || (next.depth() == 0 && !evaluate(&next.steps).is_finite())
        {
            return false;
        }
        next.error = false;
        *self.state_mut() = next;
        true
    }
}
