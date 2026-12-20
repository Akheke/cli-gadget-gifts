use crate::data::{LoadWarning, Metric};

static NORMAL_HEAD: &str = r"         ";
static ANGRY_HEAD: &str = "       # ";
static DOUBT_EYES: &str = "  [-][-]  ";
static ANGRY_EYES: &str = "  [`][']  ";
static NORMAL_MOUTH: &str = "     ^    ";
static NO_MOUTH: &str = "          ";

// Each warning contributes once. Add a point per 5 percentage points or 5 C above threshold.
fn severity(warning: &LoadWarning) -> usize {
    let base: usize = match warning.metric {
        Metric::TemperatureCelsius(_) | Metric::CpuPercent => 3,
        Metric::MemoryPercent => 2,
        Metric::DiskPercent(_) => 1,
    };
    base.saturating_add(((warning.value - warning.threshold) / 5.0) as usize)
}

fn load_level(warnings: &[LoadWarning]) -> usize {
    warnings.iter().map(severity).fold(0, usize::saturating_add)
}

pub fn render_ghost(warnings: &[LoadWarning]) -> String {
    let level = load_level(warnings);
    let (head, eyes, mouth) = match level {
        0 => (NORMAL_HEAD, DOUBT_EYES, NO_MOUTH),
        1..=2 => (NORMAL_HEAD, ANGRY_EYES, NO_MOUTH),
        _ => (ANGRY_HEAD, ANGRY_EYES, NORMAL_MOUTH),
    };
    let advice = match warnings.iter().max_by_key(|w| severity(w)) {
        None => "It's okay, but you know what happens if you let your guard down, right?".to_string(),
        Some(w) => match &w.metric {
            Metric::TemperatureCelsius(sensor) => {
                format!("{sensor} at {:.1} C! Let PC rest right now!", w.value)
            }
            Metric::CpuPercent => format!("CPU at {:.1}%! You're letting PC handle too much work!", w.value),
            Metric::MemoryPercent => {
                format!("Memory at {:.1}%! Consider the limitations of your PC!", w.value)
            }
            Metric::DiskPercent(mount) => {
                format!("{mount} is {:.1}% full! Free up space right now!", w.value)
            }
        },
    };
    format!(
        r"
         _______
       /{head}|
      |{eyes}| < {advice}
      /{mouth}]]
     /_________/"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk(value: f64) -> LoadWarning {
        LoadWarning {
            metric: Metric::DiskPercent("/data".into()),
            value,
            threshold: 90.0,
        }
    }

    #[test]
    fn faces_follow_total_level() {
        assert!(render_ghost(&[]).contains(DOUBT_EYES));
        let warnings = [disk(90.0), disk(91.0), disk(92.0)];
        for n in 1..=3 {
            assert_eq!(load_level(&warnings[..n]), n);
            let art = render_ghost(&warnings[..n]);
            assert!(art.contains(ANGRY_EYES));
            assert_eq!(art.contains(ANGRY_HEAD), n == 3);
        }
    }

    #[test]
    fn excess_and_metric_weight_increase_level() {
        assert_eq!(load_level(&[disk(94.9)]), 1);
        assert_eq!(load_level(&[disk(95.0)]), 2);
        assert_eq!(load_level(&[disk(100.0)]), 3);
        let warnings = [
            LoadWarning {
                metric: Metric::CpuPercent,
                value: 95.0,
                threshold: 85.0,
            },
            LoadWarning {
                metric: Metric::MemoryPercent,
                value: 85.0,
                threshold: 85.0,
            },
            LoadWarning {
                metric: Metric::TemperatureCelsius("sensor".into()),
                value: 80.0,
                threshold: 80.0,
            },
        ];
        assert_eq!(load_level(&warnings), 10);
        assert!(render_ghost(&warnings).contains("CPU at 95.0%"));
    }
}
