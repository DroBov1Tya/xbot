//! Embeds the commit and build date into `xbot --version`.
//! CI passes XBOT_GIT_SHA; local builds ask git; otherwise "unknown".

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=XBOT_GIT_SHA");
    println!("cargo:rerun-if-changed=../.git/HEAD");

    let sha = std::env::var("XBOT_GIT_SHA")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            Command::new("git")
                .args(["rev-parse", "--short=8", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| String::from_utf8(o.stdout).ok())
        })
        .map(|s| s.trim().chars().take(8).collect::<String>())
        .unwrap_or_else(|| "unknown".into());

    let date = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .and_then(chrono_like_date)
        .unwrap_or_else(today);

    println!("cargo:rustc-env=XBOT_GIT_SHA={sha}");
    println!("cargo:rustc-env=XBOT_BUILD_DATE={date}");
}

/// YYYY-MM-DD for a Unix timestamp, without pulling a date crate into the build.
fn chrono_like_date(secs: i64) -> Option<String> {
    let days = secs.div_euclid(86_400);
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    chrono_like_date(secs).unwrap_or_else(|| "unknown".into())
}
