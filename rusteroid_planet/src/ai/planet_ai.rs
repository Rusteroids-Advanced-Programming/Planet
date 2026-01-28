//! # The 'Planet AI' module
//!
//! This module contains the definition of 'RusteroidAI' and implementation of the 'PlanetAI' for
//! the 'RusteroidAI'.

use crate::planet_logging::{create_orchestrator_participant, create_planet_participant};
use common_game::components::planet::{DummyPlanetState, PlanetAI, PlanetState};
use common_game::components::resource::{Combinator, Generator};
use common_game::components::rocket::Rocket;
use common_game::components::sunray::Sunray;
use common_game::logging::Participant;
use common_game::protocols::planet_explorer::{ExplorerToPlanet, PlanetToExplorer};
use common_game::utils::ID;

/// Definition of the 'RusteroidAI' struct
pub struct RusteroidAI {
    pub(crate) id: ID,
    pub(crate) destroyed: bool,
    pub(crate) stopped: bool,
    pub(crate) sunray_count: usize,
    pub(crate) asteroid_count: usize,
    pub(crate) is_there_explorer: bool,
    pub(crate) cells_reserved: usize,
    pub(crate) orchestrator_participant: Participant,
    pub(crate) planet_participant: Participant,
}

impl RusteroidAI {

    /// This method creates a new instance of the 'RusteroidAI'.
    ///
    /// # Parameters
    /// - 'id': ID of the created planet
    /// - 'cells_reserved_for_rocket': amount of cells reserved for rocket building
    ///
    /// # Returns
    /// - 'RusteroidAI'
    pub fn new(id: ID, cells_reserved_for_rocket: usize) -> Self {
        Self {
            id,
            destroyed: false,
            stopped: false,
            cells_reserved: cells_reserved_for_rocket,
            sunray_count: 0,
            asteroid_count: 0,
            is_there_explorer: false,
            orchestrator_participant: create_orchestrator_participant(),
            planet_participant: create_planet_participant(id),
        }
    }
}

impl PlanetAI for RusteroidAI {

    /// Handles sunray received by the planet.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// - 'sunray': Contains the Sunray sent to the planet
    fn handle_sunray(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
        sunray: Sunray,
    ) {
        self.handle_sunray_impl(state, generator, combinator, sunray);
    }

    /// Handles asteroid received by the planet.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    ///
    /// # Returns
    /// - 'Some(rocket)' if the planet owns a rocket
    /// - 'None' if not
    fn handle_asteroid(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
    ) -> Option<Rocket> {
        self.handle_asteroid_impl(state, generator, combinator)
    }

    /// Handles internal state request received by the planet.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    ///
    /// # Returns
    /// - 'DummyPlanetState' dummy of the current planet state
    fn handle_internal_state_req(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
    ) -> DummyPlanetState {
        self.handle_internal_state_req_impl(state, generator, combinator)
    }

    /// Handles explorer messages received by the planet. Sends a response to the explorer
    /// according to the 'RusteroidAI' instructions.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// - 'msg': Contains the message received by the planet
    ///
    /// # Returns
    /// - 'Some(PlanetToExplorer)' response to the explorer message
    fn handle_explorer_msg(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
        msg: ExplorerToPlanet,
    ) -> Option<PlanetToExplorer> {
        self.handle_explorer_msg_impl(state, generator, combinator, msg)
    }

    /// This method changes the planets state to be occupied by the specified explorer.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// - 'explorer_id': ID of the explorer on the planet
    fn on_explorer_arrival(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
        explorer_id: ID,
    ) {
        self.on_explorer_arrival_impl(state, generator, combinator, explorer_id);
    }

    /// This method changes planet state to be unoccupied by the specified explorer.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    /// - 'explorer_id': ID of the explorer on the planet
    fn on_explorer_departure(
        &mut self,
        state: &mut PlanetState,
        generator: &Generator,
        combinator: &Combinator,
        explorer_id: ID,
    ) {
        self.on_explorer_departure_impl(state, generator, combinator, explorer_id);
    }

    /// This method changes the planets AI state to not stopped.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    fn on_start(&mut self, state: &PlanetState, generator: &Generator, combinator: &Combinator) {
        self.on_start_impl(state, generator, combinator);
    }

    /// This method changes the planets AI state to stopped.
    ///
    /// # Parameters
    /// - 'state': Current planet state (energy, rockets, etc.)
    /// - '_generator': Resource generator with planets basic recipes
    /// - '_combinator': Combines resources using planets complex recipes
    fn on_stop(&mut self, state: &PlanetState, generator: &Generator, combinator: &Combinator) {
        self.on_stop_impl(state, generator, combinator);
    }
}
