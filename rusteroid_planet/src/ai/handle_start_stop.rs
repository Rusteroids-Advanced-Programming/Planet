//! # The 'Handle Start Stop' module
//! 
//! This module contains the 'RusteroidAI' implementation of starting and stopping the Rusteroid
//! Planet AI.

use crate::ai::planet_ai::RusteroidAI;
use crate::planet_logging::{emit_stopped_log, send_something_received_log, sending_response_log};
use common_game::components::planet::PlanetState;
use common_game::components::resource::{Combinator, Generator};

impl RusteroidAI {
    
    /// This method changes the planets AI state to not stopped.
    /// 
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    pub(crate) fn on_start_impl(
        &mut self,
        _state: &PlanetState,
        _generator: &Generator,
        _combinator: &Combinator,
    ) {
        send_something_received_log(
            self,
            "Start AI message".to_string(),
            Some(self.orchestrator_participant.clone()),
            None,
            None,
        );
        // println!("Starting planet :) ");
        // Changes the planets AI state to not stopped
        self.stopped = false;
        sending_response_log(
            self,
            "StartAIResponse".to_string(),
            Some(self.orchestrator_participant.clone()),
            None,
        );
    }

    /// This method changes the planets AI state to stopped.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    pub(crate) fn on_stop_impl(
        &mut self,
        _state: &PlanetState,
        _generator: &Generator,
        _combinator: &Combinator,
    ) {
        // Changes the planets AI state to stopped
        self.stopped = true;
        emit_stopped_log(self, Some(self.orchestrator_participant.clone()), true);
        // println!("Planet stopped :( ");
        sending_response_log(
            self,
            "StopAIResponse".to_string(),
            Some(self.orchestrator_participant.clone()),
            None,
        );
    }
}
