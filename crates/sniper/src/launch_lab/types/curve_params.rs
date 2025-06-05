use super::*;

use carbon_core::{borsh, CarbonDeserialize};
use constant_curve::ConstantCurve;
use fixed_curve::FixedCurve;
use linear_curve::LinearCurve;

#[derive(
    CarbonDeserialize, Debug, serde::Serialize, serde::Deserialize, PartialEq, Eq, Clone, Hash
)]
pub enum CurveParams {
    Constant { data: ConstantCurve },
    Fixed { data: FixedCurve },
    Linear { data: LinearCurve },
}

impl Default for CurveParams {
    fn default() -> Self {
        Self::Constant { data: ConstantCurve::default() }
    }
}