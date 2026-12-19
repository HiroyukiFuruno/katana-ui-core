use super::TabsContextMenuCommand;

impl TabsContextMenuCommand {
    pub(in crate::visual) fn label(&self) -> &'static str {
        match self {
            Self::Close => "閉じる",
            Self::CloseOthers => "他のタブを閉じる",
            Self::CloseAll => "すべて閉じる",
            Self::CloseToRight => "右側のタブを閉じる",
            Self::CloseToLeft => "左側のタブを閉じる",
            Self::RestoreClosed => "閉じたタブを復元",
            Self::Pin => "ピン留め",
            Self::Unpin => "ピン留めを解除",
            Self::NewGroup => "新しいグループを作成",
            Self::MoveToGroup | Self::MoveToExistingGroup(_) => "グループに追加",
            Self::GroupRename => "グループ名を変更",
            Self::GroupSetColor => "グループ色を変更",
            Self::GroupCollapse => "グループを折りたたむ",
            Self::GroupExpand => "グループを展開",
            Self::GroupMove => "グループを移動",
            Self::GroupUngroup => "グループ解除",
            Self::GroupClose => "グループを閉じる",
        }
    }
}
