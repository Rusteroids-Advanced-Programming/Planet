//! # The 'Handle Asteroid' module
//!
//! This module contains the 'RusteroidAI' implementation for handling an asteroid by
//! the Rusteroid Planet.

use crate::ai::planet_ai::RusteroidAI;
use crate::ai::utils::handle_rocket_creation_result;
use crate::planet_logging::{
    asteroid_defense_log, rocket_built_log, send_something_received_log,
    send_stopped_log_to_orchestrator, sending_response_log,
};
use common_game::components::planet::PlanetState;
use common_game::components::resource::{Combinator, Generator};
use common_game::components::rocket::Rocket;

impl RusteroidAI {

    /// Handles the asteroid when it is sent to the planet. Attempts to build a new rocket
    /// if the old one is used or if there is no rocket.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// 
    /// # Returns
    /// - 'Some(rocket)' if the planet has one
    /// - 'None' if not
    pub(crate) fn handle_asteroid_impl(
        &mut self,
        state: &mut PlanetState,
        _generator: &Generator,
        _combinator: &Combinator,
    ) -> Option<Rocket> {
        send_something_received_log(
            self,
            "Asteroid".to_string(),
            Some(self.orchestrator_participant.clone()),
            Some(self.asteroid_count),
            None,
        );
        
        // Checks if the planet is stopped
        if self.stopped {
            send_stopped_log_to_orchestrator(self);
            self.destroyed = true;
            return None;
        }
        self.asteroid_count += 1;

        // println!("Received Asteroid {}", self.asteroid_count);
        
        // Takes the rocket if there is one
        let rocket = state.take_rocket();
        let result: Option<Rocket>;
        match rocket {
            // Checks if there was a rocket
            Some(rocket) => {
                result = Some(rocket);

                // println!("Rocket used for asteroid {}", self.asteroid_count);
                // Takes full energy cell to res if there is one
                let res = state.full_cell();
                match res {
                    Some((_, i)) => {
                        // Builds a new rocket to replace the used
                        let res = state.build_rocket(i);
                        handle_rocket_creation_result(res);

                        rocket_built_log(self);
                        // println!("Rocket rebuilt to guarantee safety");
                    }
                    None => {}
                }
            }
            
            // No rocket
            None => {
                // Builds one if there is energy and uses it immediately
                let res = state.full_cell();
                match res {
                    Some((_, i)) => {
                        let res = state.build_rocket(i);
                        handle_rocket_creation_result(res);
                        result = state.take_rocket();

                        rocket_built_log(self);
                        // println!("Rocket built for asteroid {}", self.asteroid_count);
                    }
                    // No energy, kills the planet
                    None => {
                        result = None;
                        self.destroyed = true;
                        // println!("Could not find a Rocket! Destroyed by the asteroid {}", self.asteroid_count);
                    }
                }
            }
        }

        asteroid_defense_log(self, &result, self.asteroid_count);
        sending_response_log(
            self,
            "Asteroid Ack".to_string(),
            Some(self.orchestrator_participant.clone()),
            None,
        );

        result
    }
}
