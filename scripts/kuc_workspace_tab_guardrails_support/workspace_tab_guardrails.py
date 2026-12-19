from pathlib import Path
from .failures import FailuresMethods
from .group_move_failures import GroupMoveFailuresMethods
from .missing_token_failures import MissingTokenFailuresMethods
from .ordering_failures import OrderingFailuresMethods
from .storybook_context_item_id_bridge_failures import StorybookContextItemIdBridgeFailuresMethods
from .storybook_drag_order_failures import StorybookDragOrderFailuresMethods
from .storybook_order_contract_failures import StorybookOrderContractFailuresMethods


class WorkspaceTabGuardrails(
    FailuresMethods,
    OrderingFailuresMethods,
    StorybookContextItemIdBridgeFailuresMethods,
    StorybookDragOrderFailuresMethods,
    StorybookOrderContractFailuresMethods,
    GroupMoveFailuresMethods,
    MissingTokenFailuresMethods,
):
    def __init__(self, root: Path) -> None:
        self.root = root
        self.base = (
            root
            / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar"
        )
