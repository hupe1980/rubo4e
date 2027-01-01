//! Time-series arithmetic over whatever decodes must not panic, and a total must
//! agree with the audit.
#![no_main]
use libfuzzer_sys::fuzz_target;
use rubo4e::current::{Energiemenge, Lastgang, Zaehlwerk, Zeitreihe};
use rubo4e::json::Bo4eJsonExt as _;
use rubo4e::timeseries::{Bo4eTimeSeries, IntervalReading};

fuzz_target!(|data: &[u8]| {
    if let Ok(v) = Lastgang::from_json(data) {
        series(&v);
        if let Some(length) = v.zeit_intervall_laenge.clone() {
            let _ = Lastgang::from_intervals(length, v.intervals());
        }
    }
    if let Ok(v) = Zeitreihe::from_json(data) {
        series(&v);
        let _ = Zeitreihe::from_intervals(v.intervals());
    }
    if let Ok(v) = Energiemenge::from_json(data) {
        let _ = v.interval().map(|i| i.quantity());
    }
    if let Ok(v) = Zaehlwerk::from_json(data) {
        let _ = v.readings();
        let _ = v.consumption();
    }
});

fn series(v: &impl Bo4eTimeSeries) {
    let report = v.audit();
    let _ = (report.coverage_ratio(), report.missing());
    for reading in v.intervals() {
        let _ = reading.quantity();
        let _ = reading.to_energiemenge();
    }
    if v.total().is_ok() {
        assert!(report.gaps.is_empty() && report.overlaps.is_empty());
        assert!(report.unplaced.is_empty() && report.unusable.is_empty());
        assert!(v.intervals().all(|r| IntervalReading::is_usable(&r)));
    }
    if let Some(period) = report.period {
        assert_eq!(v.total_over(period).is_ok(), v.total().is_ok());
    }
}
