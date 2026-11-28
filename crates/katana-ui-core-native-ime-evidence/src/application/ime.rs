use super::NativeApplication;
use winit::event_loop::ActiveEventLoop;

impl NativeApplication {
    pub(super) fn record_preedit(&mut self, event_loop: &ActiveEventLoop, text: String) {
        if !text.is_empty() {
            self.transcript.preedit = text;
            self.transcript.commit_sequence = self
                .transcript
                .commit_sequence
                .max(self.transcript.preedit_sequence)
                + 1;
            self.transcript.preedit_sequence = self.transcript.commit_sequence;
            self.transcript.native_event_observed = true;
            if !self.capture_frame() {
                event_loop.exit();
            }
        }
    }
    pub(super) fn record_commit(&mut self, event_loop: &ActiveEventLoop, text: String) {
        if !text.is_empty() {
            self.transcript.commit.push_str(&text);
            self.transcript.commit_sequence = self
                .transcript
                .preedit_sequence
                .max(self.transcript.commit_sequence)
                + 1;
            self.transcript.native_event_observed = true;
            if !self.capture_frame() {
                event_loop.exit();
            }
        }
        /* WHY: commit 済み root observation を保存した時点で一実行を終了する。 */
        if !self.transcript.preedit.is_empty() && !self.transcript.commit.is_empty() {
            event_loop.exit();
        }
    }
}
