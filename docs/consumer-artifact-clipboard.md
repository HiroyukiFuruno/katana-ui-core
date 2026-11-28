# Consumer artifact clipboard stage

`ConsumerArtifactPlanV2` can add an optional `ConsumerArtifactStageBinding::clipboard` stage
without changing `ConsumerArtifactPlanV1` or `GenericInteractionClass::FULL_EDITOR_SEQUENCE`.

The stage is bound to an opaque `ConsumerArtifactLeafId`. KUC renders the retained root and
submits actual `egui::RawInput` Copy, Cut, or Paste input. The resulting
`TextSurfaceEvent::ClipboardRequested { operation, selection_start, selection_end }` is converted
to one `ConsumerArtifactClipboardRequest` and delivered to the supplied
`ConsumerArtifactClipboardPort`.

The port owns both document storage and clipboard storage. It receives operation and selection
coordinates, never a KUC document plaintext readback. Its typed response is nonce-bound: a
mismatched operation or nonce is rejected as stale/reused. Only a Paste response may carry text;
KUC applies that text internally to the retained root.

Each resulting `ConsumerArtifactEvidence` keeps the ordinary root media, AccessKit, Unicode, and
one-shot forwarding receipt. Clipboard stages additionally provide a
`ConsumerArtifactClipboardReceipt` with operation, selection coordinates, and a document-change
bit, so a consumer can verify Copy is non-mutating while Cut and Paste modify the retained root
without exposing the body.
