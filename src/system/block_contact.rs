use crate::entities::{Ball, BlockCoordinates};
use macroquad::math::{Vec2, vec2};

pub(super) struct Contact {
    pub time: f32,
    center: Vec2,
    normal: Vec2,
}

impl Contact {
    pub fn bounce(&self, ball: &mut Ball) {
        let velocity = vec2(ball.velocity_x, ball.velocity_y);
        let reflected = velocity - 2. * velocity.dot(self.normal) * self.normal;
        (ball.velocity_x, ball.velocity_y) = (reflected.x, reflected.y);
        (ball.x, ball.y) = (self.center.x, self.center.y);
    }
}

/// Sweep a circle against the brick. Its center can touch a flat face or
/// a quarter circle of radius r around one of the four corners.
pub(super) fn contact(ball: &Ball, rect: BlockCoordinates) -> Option<Contact> {
    let lo = vec2(rect.x, rect.y);
    let hi = lo + vec2(rect.width, rect.height);
    let start = vec2(ball.prev_x, ball.prev_y);
    let end = vec2(ball.x, ball.y);
    let r = ball.radius;
    let delta = end - start;

    // Reject distant bricks before doing any divisions.
    if start.max(end).cmple(lo - r).any() || start.min(end).cmpge(hi + r).any() {
        return None;
    }

    // First entry into the box expanded by r. A stationary axis is
    // already inside the slab after the rejection above.
    let entry = |p: f32, d: f32, min: f32, max: f32| {
        if d > 0. {
            (min - r - p) / d
        } else if d < 0. {
            (max + r - p) / d
        } else {
            0.
        }
    };
    let mut time = entry(start.x, delta.x, lo.x, hi.x)
        .max(entry(start.y, delta.y, lo.y, hi.y))
        .max(0.);
    let point = start + time * delta;
    let nearest = point.clamp(lo, hi);
    let offset = point - nearest;
    let velocity = vec2(ball.velocity_x, ball.velocity_y);

    let normal = if offset.x != 0. && offset.y != 0. && offset.length_squared() >= r * r {
        // The expanded box includes empty space outside the round corner.
        // Solve |start + t * delta - corner|² = r² for the incoming root.
        let relative = start - nearest;
        let a = delta.length_squared();
        let b = relative.dot(delta);
        let discriminant = a * r * r - relative.perp_dot(delta).powi(2);
        if discriminant <= 0. {
            return None;
        }
        time = (-b - discriminant.sqrt()) / a;
        if !(0. ..1.).contains(&time) {
            return None;
        }
        (relative + time * delta).normalize()
    } else if offset == Vec2::ZERO {
        // A ball already embedded in a brick has no unique contact normal.
        -velocity.normalize_or_zero()
    } else {
        offset.normalize()
    };
    if velocity.dot(normal) >= 0. {
        return None;
    }
    Some(Contact {
        time,
        center: nearest + normal * r,
        normal,
    })
}
