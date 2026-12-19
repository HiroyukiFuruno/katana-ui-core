use super::*;

#[test]
fn primitive_kinds_and_legacy_numeric_boundaries_are_total() {
    assert_primitive_kinds();
    assert_duration_boundaries();
    assert_distance_boundaries();
    assert_eq!(
        MotionEasingToken::Standard,
        MotionPrimitiveResolver::standard_easing()
    );
}

fn assert_primitive_kinds() {
    for (primitive, kind) in [
        (
            MotionPrimitive::Fade { from: 0.0, to: 1.0 },
            MotionPrimitiveKind::Fade,
        ),
        (
            MotionPrimitive::Slide {
                distance: MotionDistanceToken::Compact,
                direction: SlideDirection::Down,
            },
            MotionPrimitiveKind::Slide,
        ),
        (
            MotionPrimitive::Scale {
                from: INITIAL_SCALE,
                to: 1.0,
                origin: ScaleOrigin::Top,
            },
            MotionPrimitiveKind::Scale,
        ),
        (
            MotionPrimitive::Shimmer {
                speed: ShimmerSpeed::Fast,
                direction: ShimmerDirection::RightToLeft,
            },
            MotionPrimitiveKind::Shimmer,
        ),
    ] {
        assert_eq!(kind, primitive.kind());
        assert_eq!(kind, MotionPrimitiveResolver::legacy_primitive(kind).kind());
    }
}

fn assert_duration_boundaries() {
    for (duration, token) in [
        (0, MotionDurationToken::Instant),
        (1, MotionDurationToken::Fast),
        (FAST_MAX, MotionDurationToken::Fast),
        (DEFAULT_MIN, MotionDurationToken::Default),
        (DEFAULT_MAX, MotionDurationToken::Default),
        (SLOW_MIN, MotionDurationToken::Slow),
    ] {
        assert_eq!(
            token,
            MotionPrimitiveResolver::token_from_duration(duration)
        );
    }
}

fn assert_distance_boundaries() {
    for (distance, token) in [
        (0, MotionDistanceToken::Compact),
        (COMPACT_LIMIT, MotionDistanceToken::Compact),
        (NORMAL_MIN, MotionDistanceToken::Default),
        (NORMAL_MAX, MotionDistanceToken::Default),
        (SPACIOUS_MIN, MotionDistanceToken::Spacious),
    ] {
        assert_eq!(
            token,
            MotionPrimitiveResolver::token_from_distance(distance)
        );
    }
}

const INITIAL_SCALE: f32 = 0.9;
const FAST_MAX: u16 = 160;
const DEFAULT_MIN: u16 = 161;
const DEFAULT_MAX: u16 = 260;
const SLOW_MIN: u16 = 261;
const COMPACT_LIMIT: u16 = 6;
const NORMAL_MIN: u16 = 7;
const NORMAL_MAX: u16 = 12;
const SPACIOUS_MIN: u16 = 13;
