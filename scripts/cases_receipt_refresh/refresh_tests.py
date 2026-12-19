import unittest
from .configuration_pipeline_covers_every_workflow_reading_local_guard import (
    ConfigurationPipelineCoversEveryWorkflowReadingLocalGuardMethods,
)
from .only_reviewed_readiness_change_can_reuse_product_evidence import (
    OnlyReviewedReadinessChangeCanReuseProductEvidenceMethods,
)
from .tampered_recorded_configuration_is_not_admitted import TamperedRecordedConfigurationIsNotAdmittedMethods


class RefreshTests(
    OnlyReviewedReadinessChangeCanReuseProductEvidenceMethods,
    ConfigurationPipelineCoversEveryWorkflowReadingLocalGuardMethods,
    TamperedRecordedConfigurationIsNotAdmittedMethods,
    unittest.TestCase,
):
    pass
