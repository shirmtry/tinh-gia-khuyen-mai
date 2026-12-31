#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

#[derive(Debug, PartialEq)]
pub struct Promotion {
    pub price: f64,
    pub saved: f64,
    pub percent: f64,
    pub required: Option<f64>,
}

/// Apply the percentage before the fixed coupon. A negative required rate means
/// the requested target already exceeds the price after applying the coupon.
pub fn promotion(base: f64, percent: f64, extra: f64, target: f64) -> Promotion {
    let price = (base * (1. - percent / 100.) - extra).max(0.);
    let saved = base - price;
    let required = (target > 0. && base > 0.).then_some((1. - (target + extra) / base) * 100.);
    Promotion {
        price,
        saved,
        percent: if base > 0. { saved / base * 100. } else { 0. },
        required,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coupon_is_deducted_after_percentage() {
        let p = promotion(200_000., 25., 10_000., 140_000.);
        assert_eq!(
            (p.price, p.saved, p.percent, p.required),
            (140_000., 60_000., 30., Some(25.))
        );
    }
    #[test]
    fn cannot_discount_below_zero() {
        let p = promotion(1_000., 60., 600., 0.);
        assert_eq!((p.price, p.percent, p.required), (0., 100., None));
    }
    #[test]
    fn reverse_calculation_handles_missing_base_or_high_target() {
        assert_eq!(promotion(0., 20., 0., 1.).required, None);
        assert!(promotion(500., 5., 0., 600.).required.unwrap() < 0.);
    }
}
