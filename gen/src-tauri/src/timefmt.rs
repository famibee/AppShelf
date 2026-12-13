// 時刻の文字列化。日付クレートも `date` コマンドも使わない（Windows には `date` コマンドが無い）。

use std::time::{SystemTime, UNIX_EPOCH};

fn utc_parts(t: SystemTime) -> (i64, u32, u32, u64, u64, u64) {
	let secs = t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
	let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
	// 1970-01-01からの日数を年月日へ（Howard Hinnantのcivil_from_days）
	let z = days + 719_468;
	let era = z.div_euclid(146_097);
	let doe = z.rem_euclid(146_097);
	let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
	let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
	let mp = (5 * doy + 2) / 153;
	let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
	let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
	let year = yoe + era * 400 + i64::from(month <= 2);
	(year, month, day, rem / 3600, rem % 3600 / 60, rem % 60)
}

/// 例: 2026-12-13T01:02:03Z
pub fn iso8601_utc(t: SystemTime) -> String {
	let (y, mo, d, h, mi, s) = utc_parts(t);
	format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// 画面表示用。mac はローカル時刻、それ以外は UTC（末尾に明記する）
pub fn display(t: SystemTime) -> String {
	#[cfg(target_os = "macos")]
	{
		let secs = t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
		if let Ok(o) = std::process::Command::new("/bin/date").args(["-r", &secs.to_string(), "+%Y-%m-%d %H:%M"]).output() {
			let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
			if !s.is_empty() { return s; }
		}
	}
	let (y, mo, d, h, mi, _) = utc_parts(t);
	format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02} UTC")
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::time::Duration;

	#[test]
	fn formats_known_instants() {
		let at = |secs| iso8601_utc(UNIX_EPOCH + Duration::from_secs(secs));
		assert_eq!(at(0), "1970-01-01T00:00:00Z");
		assert_eq!(at(951_782_400), "2000-02-29T00:00:00Z");
		assert_eq!(at(1_798_761_599), "2026-12-31T23:59:59Z");
	}
}
