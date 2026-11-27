#![deny(unsafe_code)]
// #![deny(clippy::pedantic)]

use std::fmt::Debug;
use conformance::chart::{Action, Chart, GenError, Outcome, Rejection, Report, ShipView, SpectatorView};
use shared::{IslandId, Params, Round, Seed, ShipId};
use geometry::{Cell, DefaultMap, Map};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

struct ChartTest {

}

impl Chart for ChartTest {
    type ValidatedAction = ();

    fn generate(seed: Seed, params: &Params) -> Result<Self, GenError> {
        todo!()
    }

    fn validate(&self, ship: ShipId, action: &Action) -> Result<Self::ValidatedAction, Rejection> {
        todo!()
    }

    fn apply(&mut self, action: Self::ValidatedAction) -> Vec<Report> {
        todo!()
    }

    fn advance_round(&mut self) -> Vec<Report> {
        todo!()
    }

    fn view_for(&self, ship: ShipId) -> Option<ShipView> {
        todo!()
    }

    fn spectator_view(&self) -> SpectatorView {
        todo!()
    }

    fn outcome(&self) -> Option<Outcome> {
        todo!()
    }

    fn params(&self) -> Params {
        todo!()
    }

    fn map(&self) -> &impl Map {
        let map: &DefaultMap = todo!();
        map
    }

    fn weather_seed(&self) -> Seed {
        todo!()
    }

    fn round(&self) -> Round {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
