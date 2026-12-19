from .context import LOCAL_ENVIRONMENT, state
from .d import configuration_results, receipt


class TamperedRecordedConfigurationIsNotAdmittedMethods:
    def test_tampered_recorded_configuration_is_not_admitted(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        refreshed["configuration_results"][0]["exit_code"] = 1
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))

    def test_full_gate_validates_recorded_context_without_reading_current_environment(self):
        refreshed = state.refresh_workflow_receipt(receipt(self.before), self.workflow, LOCAL_ENVIRONMENT, configuration_results())
        self.assertTrue(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))
        refreshed["local_context"] = {"platform": "linux"}
        self.assertFalse(state.refreshed_receipt_matches_full_gate(refreshed, self.workflow))
