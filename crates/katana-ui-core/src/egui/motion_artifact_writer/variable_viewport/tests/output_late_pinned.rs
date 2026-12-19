use super::*;

#[cfg(unix)]
#[test]
fn pinned_directories_reject_late_output_entries_without_changing_receipts() {
    for target_name in [
        VARIABLE_VIEWPORT_GIF_FILENAME,
        VARIABLE_VIEWPORT_MP4_FILENAME,
        VARIABLE_VIEWPORT_MANIFEST_FILENAME,
    ] {
        for entry_kind in ReplacementKind::ALL {
            let root = temp_dir(&format!("late-{target_name}-{}", entry_kind.label()));
            let source = root.join("source");
            let output = root.join("output");
            std::fs::create_dir_all(&source).expect("source directory should create");
            std::fs::create_dir_all(&output).expect("output directory should create");
            let sequence = variable_sequence(&source);
            let input = receipt_snapshot(&sequence);
            let output_capability =
                open_output_directory(&output).expect("output directory should open");
            claim_public_staging_directory(&output_capability, &output)
                .expect("staging claim should succeed");
            let scratch = root.join("scratch");
            std::fs::create_dir_all(&scratch).expect("scratch directory should create");
            let staged = scratch.join("staged-output");
            std::fs::write(&staged, b"staged output").expect("staged output should write");
            let target = output.join(target_name);

            install_late_output_entry(entry_kind, &source, &target, &input);

            let original_target_bytes = std::fs::read(&target).ok();
            let original_link = std::fs::read_link(&target).ok();
            assert_eq!(
                publish_scratch_file(&staged, &output_capability, target_name, &target),
                Err(VariableViewportMotionArtifactError::OccupiedOutputTarget {
                    path: target.clone(),
                })
            );
            assert_eq!(std::fs::read(&target).ok(), original_target_bytes);
            assert_eq!(std::fs::read_link(&target).ok(), original_link);
            assert_eq!(
                std::fs::read(&staged).expect("staged output should remain readable"),
                b"staged output"
            );
            assert_receipt_snapshot_is_preserved(&sequence, &input);
        }
    }
}

#[cfg(unix)]
pub(super) fn install_late_output_entry(
    entry_kind: ReplacementKind,
    source: &Path,
    target: &Path,
    input: &[ReceiptSnapshot],
) {
    use std::os::unix::fs::symlink;

    match entry_kind {
        ReplacementKind::Regular => {
            std::fs::write(target, b"existing output").expect("late regular output should write")
        }
        ReplacementKind::Hardlink => {
            std::fs::hard_link(&input[0].0, target).expect("late hard link should create")
        }
        ReplacementKind::Symlink => {
            symlink(&input[0].0, target).expect("late symlink should create");
        }
        ReplacementKind::DanglingSymlink => symlink(source.join("missing-output"), target)
            .expect("late dangling symlink should create"),
    }
}

#[test]
fn pinned_output_allows_exactly_one_concurrent_final_output() {
    let output = temp_dir("concurrent-final-publish");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let scratch = temp_dir("concurrent-final-publish-scratch");
    let target = output.join(VARIABLE_VIEWPORT_GIF_FILENAME);
    let results = concurrent_final_publish(&output_capability, &scratch, &target);
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert_eq!(
        results
            .iter()
            .filter(|result| {
                matches!(result, Err(VariableViewportMotionArtifactError::OccupiedOutputTarget { path }) if path == &target)
            })
            .count(),
        1
    );
    let published = std::fs::read(&target).expect("one output should publish");
    assert!(published == b"first" || published == b"second");
}

pub(super) fn concurrent_final_publish(
    output: &cap_std::fs::Dir,
    scratch: &Path,
    target: &Path,
) -> [Result<same_file::Handle, VariableViewportMotionArtifactError>; 2] {
    let first = scratch.join("first-output");
    let second = scratch.join("second-output");
    std::fs::write(&first, b"first").expect("first staged output should write");
    std::fs::write(&second, b"second").expect("second staged output should write");
    let first_output = output.try_clone().expect("output directory should clone");
    let second_output = output.try_clone().expect("output directory should clone");
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let first_worker = scope.spawn(|| {
            barrier.wait();
            publish_scratch_file(
                &first,
                &first_output,
                VARIABLE_VIEWPORT_GIF_FILENAME,
                target,
            )
        });
        let second_worker = scope.spawn(|| {
            barrier.wait();
            publish_scratch_file(
                &second,
                &second_output,
                VARIABLE_VIEWPORT_GIF_FILENAME,
                target,
            )
        });
        [
            first_worker.join().expect("first publisher should finish"),
            second_worker
                .join()
                .expect("second publisher should finish"),
        ]
    })
}

#[test]
fn output_directory_open_preserves_io_errors() {
    let root = temp_dir("staging-claim-io");
    let output = root.join("not-a-directory");
    std::fs::write(&output, b"file").expect("output blocker should write");
    assert!(matches!(
        open_output_directory(&output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
}

#[test]
fn fixed_dimension_writer_still_rejects_variable_viewports() {
    let root = temp_dir("fixed-contract");
    let sequence = variable_sequence(&root);
    assert!(matches!(
        MotionArtifactWriter::new().write_opaque(&sequence, &root.join("output")),
        Err(MotionArtifactError::WrongDimensions { .. })
    ));
}
