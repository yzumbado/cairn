---
# Observation Artifact Template
# Output of EXPERIMENT blocks. Input to DECIDE blocks.
required_fields:
  - condition
  - metrics
  - notes
storage_path: "experiments/<experiment_id>/<condition>/observation.md"
---

# Observation: {{artifact_id}}

## Condition
<!-- What was being tested (e.g., "vanilla" or "cairn") -->

## Metrics
<!-- Key-value pairs of measured outcomes -->
duration_minutes: ""
drift_incidents: ""
human_interventions: ""
verify_first_pass_rate: ""

## Notes
<!-- Free-text observations from the session -->
