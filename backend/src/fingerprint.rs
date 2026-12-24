//! Offline Dubias scoring; model requests always travel through the host.
use lmfpd::{Analysis, Detector, Output};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub prompt: String,
    pub expected_count: u64,
    pub parsed_count: usize,
    pub answer: String,
    pub response_model: Option<String>,
    pub request_id: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub reference_built_at: String,
    pub analysis: Analysis,
    pub samples: Vec<Sample>,
}

static DETECTOR: OnceLock<Result<Detector, String>> = OnceLock::new();

pub(crate) fn detector() -> Result<&'static Detector, String> {
    DETECTOR
        .get_or_init(|| {
            Detector::from_bytes(
                include_bytes!("../data/unified_bank.json"),
                include_bytes!("../data/shared_detector.bin"),
            )
            .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub(crate) fn analyze(mut samples: Vec<Sample>) -> Result<Report, String> {
    let detector = detector()?;
    let outputs: Vec<Output> = samples
        .iter()
        .map(|sample| Output {
            text: if sample.error.is_none() {
                sample.answer.clone()
            } else {
                String::new()
            },
            expected_count: sample.expected_count,
        })
        .collect();
    let mut analysis = detector
        .analyze(&outputs, false)
        .map_err(|error| error.to_string())?;
    analysis.results.truncate(5);
    // Persist only bounded numeric samples after scoring the original replies.
    for sample in &mut samples {
        sample.answer = lmfpd::parse_numbers(&sample.answer)
            .into_iter()
            .take(sample.expected_count as usize)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(", ");
    }
    Ok(Report {
        reference_built_at: detector.built_at().to_owned(),
        analysis,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upstream_fixtures_preserve_predictions_and_probabilities() {
        let fixtures: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/dubias-analyze.json")).unwrap();
        let detector = detector().unwrap();
        for case in fixtures["cases"].as_array().unwrap() {
            let outputs: Vec<lmfpd::Output> =
                serde_json::from_value(case["outputs"].clone()).unwrap();
            let actual = detector
                .analyze(&outputs, case["strict"].as_bool().unwrap())
                .unwrap();
            let actual = serde_json::to_value(actual).unwrap();
            let expected = &case["expected"];
            for key in [
                "decision",
                "prediction",
                "family_prediction",
                "used_outputs",
                "probability_status",
            ] {
                assert_eq!(actual[key], expected[key], "{}: {key}", case["name"]);
            }
            match (
                actual["probability"].as_f64(),
                expected["probability"].as_f64(),
            ) {
                (Some(a), Some(b)) => assert!((a - b).abs() < 1e-6, "{}", case["name"]),
                (None, None) => {}
                _ => panic!("probability differs: {}", case["name"]),
            }
        }
    }
    #[test]
    fn embedded_data_is_consistent_and_empty_samples_never_predict() {
        let samples = (0..3)
            .map(|_| Sample {
                prompt: String::new(),
                expected_count: 300,
                parsed_count: 0,
                answer: String::new(),
                response_model: None,
                request_id: None,
                error: Some("request failed".into()),
            })
            .collect();
        let report = analyze(samples).unwrap();
        assert_eq!(report.analysis.decision, lmfpd::Decision::Unscorable);
        assert!(report.analysis.results.is_empty());
        assert!(report.analysis.probability.is_none());
        assert!(!report.reference_built_at.is_empty());
    }
}
