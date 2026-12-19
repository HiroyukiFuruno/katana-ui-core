use super::*;

#[test]
fn bounded_receipt_read_enforces_boundary_growth_and_io_errors() {
    struct ReadFailure;

    impl std::io::Read for ReadFailure {
        fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("reader failed"))
        }
    }

    let root = temp_dir("bounded-receipt-read");
    let path = root.join("bytes");
    std::fs::write(&path, b"abc").expect("bounded fixture should write");
    assert_eq!(
        frames::read_bounded_file(&path, 3).expect("exactly bounded file should read"),
        b"abc"
    );
    let initial_length = std::fs::metadata(&path)
        .expect("bounded fixture metadata should read")
        .len();
    let reader = std::fs::File::open(&path).expect("bounded fixture should open");
    let mut appender = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .expect("bounded fixture should reopen for append");
    std::io::Write::write_all(&mut appender, b"d")
        .expect("bounded fixture should grow after opening reader");
    assert_eq!(
        frames::read_bounded(reader, initial_length, 3),
        Err(MotionArtifactError::InvalidSettings)
    );
    assert!(matches!(
        frames::read_bounded(std::io::Cursor::new(b"abcd"), 0, 3),
        Err(MotionArtifactError::InvalidSettings)
    ));
    assert!(matches!(
        frames::read_bounded(ReadFailure, 0, 3),
        Err(MotionArtifactError::Io(_))
    ));
    assert!(matches!(
        frames::read_bounded(std::io::Cursor::new([]), u64::MAX, 3),
        Err(MotionArtifactError::InvalidSettings)
    ));
    assert!(matches!(
        frames::read_bounded(std::io::Cursor::new([]), 0, u64::MAX),
        Err(MotionArtifactError::InvalidSettings)
    ));
    assert!(matches!(
        frames::read_bounded_file(&root.join("missing"), 3),
        Err(MotionArtifactError::Io(_))
    ));
}

#[test]
fn public_staging_claim_serializes_exports() {
    let output = temp_dir("concurrent-staging-claim");
    let first_output = open_output_directory(&output).expect("output directory should open");
    let second_output = first_output
        .try_clone()
        .expect("output directory should clone");
    let staging = output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    let barrier = std::sync::Barrier::new(2);
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            barrier.wait();
            claim_public_staging_directory(&first_output, &output)
        });
        let second = scope.spawn(|| {
            barrier.wait();
            claim_public_staging_directory(&second_output, &output)
        });
        [
            first.join().expect("first claim should finish"),
            second.join().expect("second claim should finish"),
        ]
    });
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert_eq!(
        results.iter().filter(|result| {
            matches!(result, Err(VariableViewportMotionArtifactError::OccupiedOutputTarget { path }) if path == &staging)
        }).count(),
        1
    );
    assert!(staging.is_dir());
}

#[cfg(unix)]
#[test]
fn public_staging_identity_rejects_a_replacement_after_capability_writes() {
    use std::os::unix::fs::symlink;

    let root = temp_dir("pinned-staging-identity-replacement");
    let output = root.join("output");
    let replacement = root.join("replacement");
    std::fs::create_dir(&replacement).expect("replacement directory should create");
    let output_capability = open_output_directory(&output).expect("output directory should open");
    let staging_capability = claim_public_staging_directory(&output_capability, &output)
        .expect("staging claim should succeed");
    write_new_output(
        &staging_capability,
        "frame-000.png",
        &output
            .join(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .join("frame-000.png"),
        b"safe frame",
    )
    .expect("pinned staging should write before replacement");
    let displaced_staging = root.join("displaced-staging");
    std::fs::rename(
        output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY),
        &displaced_staging,
    )
    .expect("staging directory should rename");
    symlink(
        &replacement,
        output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY),
    )
    .expect("replacement staging symlink should create");

    assert!(matches!(
        verify_public_output_directories(&output_capability, &staging_capability, &output),
        Err(VariableViewportMotionArtifactError::Motion(
            MotionArtifactError::Io(_)
        ))
    ));
    assert_eq!(
        std::fs::read(displaced_staging.join("frame-000.png"))
            .expect("pinned frame should remain in displaced staging"),
        b"safe frame"
    );
}

#[cfg(unix)]
#[test]
fn public_staging_open_rejects_a_symlink_after_claim() {
    let output = temp_dir("late-staging-symlink");
    let source = temp_dir("late-staging-symlink-source");
    let sequence = variable_sequence(&source);
    let staging = output.join(VARIABLE_VIEWPORT_STAGING_DIRECTORY);
    let output_capability = open_output_directory(&output).expect("output directory should open");
    output_capability
        .create_dir(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
        .expect("staging claim should succeed");
    std::fs::remove_dir(&staging).expect("claimed staging should remove");
    std::os::unix::fs::symlink(&source, &staging).expect("late symlink should create");
    assert!(
        output_capability
            .open_dir_nofollow(VARIABLE_VIEWPORT_STAGING_DIRECTORY)
            .is_err()
    );
    assert!(load_receipts(sequence.receipts()).is_ok());
}
