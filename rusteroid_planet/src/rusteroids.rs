//! # The 'Rusteroids Planet'
//!
//! This file contains the definition and implementation of the Rusteroids Planet.

use crate::ai::planet_ai::RusteroidAI;
use common_game::components::planet::{Planet, PlanetType};
use common_game::components::resource::BasicResourceType::Carbon;
use common_game::components::resource::ComplexResourceType;
use common_game::protocols::orchestrator_planet::{OrchestratorToPlanet, PlanetToOrchestrator};
use common_game::protocols::planet_explorer::ExplorerToPlanet;
use common_game::utils::ID;
use crossbeam_channel::{Receiver, Sender};

/// Definition of the Rusteroids planet
pub struct Rusteroids {
    pub planet: Planet,
}

impl Rusteroids {

    /// Creates a new instance of the Rusteroids planet.
    ///
    /// # Parameters
    /// - 'id': ID of the planet
    /// - 'cells_reserved_for_rockets': amount of EnergyCells reserved for rocket creation
    /// - 'rx': Channel for receiving messages from the 'Orchestrator'
    /// - 'sx': Channel for sending messages to the 'Orchestrator'
    /// - 'explorer_rx': Channel for receiving messages from current explorer on the planet
    ///
    /// # Returns
    /// - 'OK(planet)' if planet creation successful
    /// - 'Err(String)' if unsuccessful
    pub fn new(
        id: ID,
        cells_reserved_for_rockets: usize,
        rx: Receiver<OrchestratorToPlanet>,
        sx: Sender<PlanetToOrchestrator>,
        explorer_rx: Receiver<ExplorerToPlanet>,
    ) -> Result<Self, String> {
        // Defines planet type
        let planet_type = PlanetType::A;
        // Creates RusteroidsAI
        let ai = RusteroidAI::new(id, cells_reserved_for_rockets);
        // Gets generation rules for Carbon
        let gen_rules = vec![Carbon];
        // Creates empty combination rules vector
        let comb_rules: Vec<ComplexResourceType> = Vec::new();

        // Creates new planet instance
        let planet = Planet::new(
            id,
            planet_type,
            Box::new(ai),
            gen_rules,
            comb_rules,
            (rx, sx),
            explorer_rx,
        );
        // Returns the result
        match planet {
            Err(e) => Err(e),
            Ok(planet) => Ok(Self { planet }),
        }
    }
}
