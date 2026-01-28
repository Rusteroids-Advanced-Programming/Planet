//! # The 'Handle Internal State' module
//! 
//! This module contains the 'RusteroidAI' implementation for handling
//! internal state request.

use crate::ai::planet_ai::RusteroidAI;
use crate::planet_logging::send_something_received_log;
use common_game::components::planet::{DummyPlanetState, PlanetState};
use common_game::components::resource::{Combinator, Generator};

impl RusteroidAI {
    
    /// This method handles the internal state request of the planet.
    /// 
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// 
    /// # Returns
    /// - 'DummyPlanetState' dummy of the current planet state
    pub(crate) fn handle_internal_state_req_impl(
        &mut self,
        state: &mut PlanetState,
        _generator: &Generator,
        _combinator: &Combinator,
    ) -> DummyPlanetState {
        send_something_received_log(
            self,
            "Internal State Req".to_string(),
            Some(self.orchestrator_participant.clone()),
            None,
            None,
        );
        // Creates dummy clone of planet state and returns it
        state.to_dummy()
    }
}
