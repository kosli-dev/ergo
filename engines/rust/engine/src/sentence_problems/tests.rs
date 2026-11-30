use super::*;
use serde_json::json;

#[test]
fn a_check_under_assert_that_does_not_parse_gives_its_place_column_and_expected_words() {
    let policy = json!({
        "requirements": {
            "prod_deploy": {
                "subject": "deployment",
                "checks": {
                    "fresh": {"assert": "deployed_at is at most 7 days after built_at"},
                    "ok": "approvals is at least 2"
                }
            }
        }
    });
    assert_eq!(
        of(&policy),
        json!([{
            "place": "/requirements/prod_deploy/checks/fresh/assert",
            "message": "doesn't parse",
            "column": 26,
            "expected": ["and", "followed", "ignoring", "plus"]
        }])
    );
}
