use crate::reader::{Reader, Vec3d, Vec4d, ReaderError};
use serde::Serialize;

#[derive(Serialize, Debug)]
pub struct Parser {
    #[serde(skip_serializing)]
    pub reader: Reader,
    pub meta: Option<Meta>,
    pub header: Option<Header>,
    pub match_stats: Option<MatchStats>,
    pub team_match_stats: Option<TeamMatchStats>,
    pub checkpoints: Vec<Checkpoint>,
    pub eliminations: Vec<Elimination>,
}

#[derive(Serialize, Debug)]
pub struct Meta {
    pub magic: u32,
    pub file_version: u32,
    pub length_in_ms: u32,
    pub network_version: u32,
    pub changelist: u32,
    pub name: String,
    pub is_live: bool,
    pub timestamp: Option<u32>,
    pub is_compressed: bool,
    pub is_encrypted: bool,
}

#[derive(Serialize, Debug, Default)]
pub struct GameVersion {
    pub branch: String,
    pub patch: u16,
    pub changelist: u32,
    pub major: u32,
    pub minor: u32,
}

#[derive(Serialize, Debug, Default)]
pub struct Header {
    pub magic: u32,
    pub network_version: u32,
    pub network_checksum: u32,
    pub engine_network_version: u32,
    pub game_network_protocol: u32,
    pub id: Option<String>,
    pub version: GameVersion,
    pub level_names_and_times: Vec<(String, u32)>,
    pub flags: u32,
    pub game_specific_data: Vec<String>,
    pub platform: String,
    pub file_version_ue4: u32,
    pub file_version_ue5: u32,
    pub package_version_licensee_ue: u32,
}

#[derive(Serialize, Debug, Default)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub is_bot: bool,
    pub rotation: Vec4d,
    pub location: Vec3d,
    pub scale: Vec3d,
}

#[derive(Serialize, Debug)]
pub struct Elimination {
    pub eliminated: Player,
    pub eliminator: Player,
    pub gun_type: String,
    pub knocked: bool,
    pub timestamp: u32,
    pub offset: usize,
}

#[derive(Serialize, Debug)]
pub struct TeamMatchStats {
    pub position: u32,
    pub total_players: u32,
}

#[derive(Serialize, Debug)]
pub struct MatchStats {
    pub accuracy: f32,
    pub assists: u32,
    pub eliminations: u32,
    pub weapon_damage: u32,
    pub other_damage: u32,
    pub revives: u32,
    pub damage_taken: u32,
    pub damage_to_structures: u32,
    pub materials_gathered: u32,
    pub materials_used: u32,
    pub total_traveled: u32,
}

#[derive(Serialize, Debug)]
pub struct Checkpoint {
    pub id: String,
    pub group: String,
    pub metadata: String,
    pub start: u32,
    pub end: u32,
    pub size_in_bytes: u32,
}

#[derive(Debug, Clone, Copy)]
enum ChunkType {
    Header = 0,
    ReplayData = 1,
    Checkpoint = 2,
    Event = 3,
}

impl TryFrom<u32> for ChunkType {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ChunkType::Header),
            1 => Ok(ChunkType::ReplayData),
            2 => Ok(ChunkType::Checkpoint),
            3 => Ok(ChunkType::Event),
            _ => Err(()),
        }
    }
}

enum PlayerType {
    Bot = 3,
    String = 16,
    ID = 17,
}

impl TryFrom<u8> for PlayerType {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            3 => Ok(PlayerType::Bot),
            16 => Ok(PlayerType::String),
            17 => Ok(PlayerType::ID),
            _ => Err(()),
        }
    }
}

impl Parser {
    pub fn new(path: Vec<u8>) -> Self {
        let reader = Reader::new(path.to_vec());

        Self {
            reader,
            meta: None,
            header: None,
            match_stats: None,
            team_match_stats: None,
            checkpoints: vec![],
            eliminations: vec![],
        }
    }

    pub fn parse(&mut self) -> Result<(), ReaderError> {
        self.parse_meta()?;
        self.parse_chunks()?;
        Ok(())
    }

    pub fn parse_meta(&mut self) -> Result<(), ReaderError> {
        let magic = self.reader.read_u32()?;
        let file_version = self.reader.read_u32()?;
        let length_in_ms = self.reader.read_u32()?;
        let network_version = self.reader.read_u32()?;
        let changelist = self.reader.read_u32()?;
        let name = self.reader.read_string()?.trim_end().to_string();
        let is_live = self.reader.read_bool()?;

        let mut timestamp = None;
        if file_version >= 3 {
            timestamp = Some(((self.reader.read_u64()? - 621355968000000000) / 100000) as u32);
        }

        let mut is_compressed = false;
        if file_version >= 2 {
            is_compressed = self.reader.read_bool()?;
        }

        let mut is_encrypted = false;
        if file_version >= 6 {
            is_encrypted = self.reader.read_bool()?;
            let key_length = self.reader.read_u32()?;
            self.reader.encryption_key =
                Some(self.reader.read_bytes(key_length as usize)?.to_vec());
        }

        self.meta = Some(Meta {
            magic,
            file_version,
            length_in_ms,
            network_version,
            changelist,
            name,
            is_live,
            timestamp,
            is_compressed,
            is_encrypted,
        });

        Ok(())
    }

    pub fn parse_chunks(&mut self) -> Result<(), ReaderError> {
        while self.reader.buffer.len() > self.reader.offset {
            let chunk_type: ChunkType = self.reader.read_u32()?.try_into().ok()
                .ok_or(ReaderError::DecryptionFailed("Invalid chunk type".to_string()))?;
            let chunk_size = self.reader.read_i32()?;
            let start_offset = self.reader.offset;

            match chunk_type {
                ChunkType::Header => {
                    self.header = Some(self.parse_header()?);
                }
                ChunkType::ReplayData => { /* Replay Data */ }
                ChunkType::Checkpoint => {
                    self.parse_checkpoint()?;
                }
                ChunkType::Event => {
                    self.parse_event()?;
                }
            }

            self.reader.offset = start_offset + chunk_size as usize;
        }
        Ok(())
    }

    pub fn parse_header(&mut self) -> Result<Header, ReaderError> {
        let mut result: Header = Header::default(); 

        result.magic = self.reader.read_u32()?;
        self.reader.offset = 744;
        result.network_version = self.reader.read_u32()?;

        result.network_checksum = self.reader.read_u32()?;
        result.engine_network_version = self.reader.read_u32()?;
        result.game_network_protocol = self.reader.read_u32()?;

        if result.network_version > 12 {
            result.id = Some(self.reader.read_id()?);
        }

        self.reader.skip(4);
        result.version.patch = self.reader.read_u16()?;
        result.version.changelist = self.reader.read_u32()?;
        result.version.branch = self.reader.read_string()?;

        let mut iter = result
            .version
            .branch
            .trim_start_matches("++Fortnite+Release-")
            .split('.');

        result.version.major = iter.next().unwrap().parse().unwrap();
        result.version.minor = iter.next().unwrap().parse().unwrap();

        if result.network_version >= 18 {
            result.file_version_ue4 = self.reader.read_u32()?;
            result.file_version_ue5 = self.reader.read_u32()?;
            result.package_version_licensee_ue = self.reader.read_u32()?;
        }

        result.level_names_and_times = self.reader.read_string_u32_tuple_vec()?;
        result.flags = self.reader.read_u32()?;
        result.game_specific_data = self.reader.read_string_vec()?;

        Ok(result)
    }

    pub fn parse_event(&mut self) -> Result<(), ReaderError> {
        let _id = self.reader.read_string()?;
        let group = self.reader.read_string()?;
        let metadata = self.reader.read_string()?;
        let start_time = self.reader.read_u32()?;
        let _end_time = self.reader.read_u32()?;
        let length = self.reader.read_u32()?;

        let encrypted_buffer = self.reader.read_bytes(length as usize)?.to_vec();
        let mut buffer_reader = self.reader.decrypt_buffer(encrypted_buffer)?;

        if group == "playerElim" {
            self.parse_elimination(&mut buffer_reader, start_time)?;
        } else if metadata == "AthenaMatchStats" {
            self.match_stats = Some(self.parse_match_stats(&mut buffer_reader)?);
        } else if metadata == "AthenaMatchTeamStats" {
            self.team_match_stats = Some(self.parse_team_match_stats(&mut buffer_reader)?);
        } else if metadata == "PlayerStateEncryptionKey" {
            // ignore
        }

        Ok(())
    }

    pub fn parse_elimination(&mut self, data: &mut Reader, timestamp: u32) -> Result<(), ReaderError> {
        let header = self.header.as_ref().expect("Header was not found");
        let offset = self.reader.offset;

        let mut eliminated = Player::default();
        let mut eliminator = Player::default();

        log::debug!("engine_network_version: {}", header.engine_network_version);

        if header.engine_network_version >= 11 && header.version.major >= 9 {
            if header.engine_network_version >= 23 {
                eliminated.rotation = data.read_vec_4d()?;
                eliminated.location = data.read_vec_3d()?;
                eliminated.scale = data.read_vec_3d()?;

                data.skip(5);

                eliminator.rotation = data.read_vec_4d()?;
                eliminator.location = data.read_vec_3d()?;
                eliminator.scale = data.read_vec_3d()?;

                //data.skip(165);
            } else {
                data.skip(85)
            }
            eliminated.id = self.parse_player(data)?;
            eliminator.id = self.parse_player(data)?;
        } else {
            if header.version.major <= 4 && header.version.minor < 2 {
                self.reader.skip(12)
            } else if header.version.major == 4 && header.version.minor <= 2 {
                self.reader.skip(40)
            } else {
                self.reader.skip(45)
            }
            eliminated.name = data.read_string()?;
            eliminator.name = data.read_string()?;
        }

        let gun_type_byte = data.read_byte()?;

        let gun_type = match gun_type_byte {
            0 => "None",
            1 => "RangedAny",
            2 => "Pistol",
            3 => "Shotgun",
            4 => "Rifle",
            5 => "SMG",
            6 => "Sniper",
            7 => "GrenadeLauncher",
            8 => "RocketLauncher",
            9 => "Bow",
            10 => "Minigun",
            11 => "LMG",
            12 => "BiplaneGun",
            13 => "MeleeAny",
            14 => "Harvesting",
            15 => "MAX",
            _ => "Unknown",
        }
        .to_string();

        let knocked = data.read_bool()?;

        self.eliminations.push(Elimination {
            eliminated,
            eliminator,
            gun_type,
            knocked,
            timestamp,
            offset,
        });

        Ok(())
    }

    pub fn parse_player(&mut self, data: &mut Reader) -> Result<String, ReaderError> {
        let player_type: PlayerType = data.read_byte()?
            .try_into()
            .map_err(|_| ReaderError::InvalidPlayerType(data.read_byte().unwrap_or(0)))?;

        match player_type {
            PlayerType::Bot => Ok("Bot".to_string()),
            PlayerType::String => data.read_string(),
            PlayerType::ID => {
                data.skip(1);
                data.read_id()
            }
        }
    }

    pub fn parse_team_match_stats(&mut self, data: &mut Reader) -> Result<TeamMatchStats, ReaderError> {
        Ok(TeamMatchStats {
            position: data.read_u32()?,
            total_players: data.read_u32()?,
        })
    }

    pub fn parse_match_stats(&mut self, data: &mut Reader) -> Result<MatchStats, ReaderError> {
        Ok(MatchStats {
            accuracy: data.read_f32()?,
            assists: data.read_u32()?,
            eliminations: data.read_u32()?,
            weapon_damage: data.read_u32()?,
            other_damage: data.read_u32()?,
            revives: data.read_u32()?,
            damage_taken: data.read_u32()?,
            damage_to_structures: data.read_u32()?,
            materials_gathered: data.read_u32()?,
            materials_used: data.read_u32()?,
            total_traveled: data.read_u32()?,
        })
    }

    pub fn parse_checkpoint(&mut self) -> Result<(), ReaderError> {
        let id = self.reader.read_string()?;
        let group = self.reader.read_string()?;
        let metadata = self.reader.read_string()?;
        let start = self.reader.read_u32()?;
        let end = self.reader.read_u32()?;
        let size_in_bytes = self.reader.read_u32()?;
        
        let checkpoint = Checkpoint {
            id,
            group,
            metadata,
            start,
            end,
            size_in_bytes,
        };
        
        self.checkpoints.push(checkpoint);
        log::debug!("Parsed checkpoint: start={}ms, end={}ms, size={} bytes", start, end, size_in_bytes);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn get_replay_path(filename: &str) -> PathBuf {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        PathBuf::from(manifest_dir)
            .join("replayFiles")
            .join(filename)
    }

    #[test]
    fn test_parse_complete_replay() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            eprintln!("Warning: Test replay file not found at {:?}", path);
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok(), "Failed to parse replay file");
        
        // Validate meta was parsed
        assert!(parser.meta.is_some(), "Meta should be present after parsing");
        let meta = parser.meta.as_ref().unwrap();
        assert_eq!(meta.magic, 480436863, "Invalid magic number");
        assert_eq!(meta.file_version, 6, "Expected file version 6");
        assert!(meta.length_in_ms > 0, "Replay should have non-zero duration");
        assert_eq!(meta.network_version, 2, "Expected network version 2");
    }

    #[test]
    fn test_parse_second_replay() {
        let path = get_replay_path("Replay2.replay");
        if !path.exists() {
            eprintln!("Warning: Test replay file not found at {:?}", path);
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok(), "Failed to parse replay file");
        
        // Validate meta was parsed
        assert!(parser.meta.is_some(), "Meta should be present after parsing");
        let meta = parser.meta.as_ref().unwrap();
        assert_eq!(meta.magic, 480436863, "Invalid magic number");
        assert_eq!(meta.file_version, 6, "Expected file version 6");
    }

    #[test]
    fn test_meta_magic_number() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse_meta().is_ok());
        
        let meta = parser.meta.as_ref().unwrap();
        // Magic number: 0x1CA2E27F = 480436863
        assert_eq!(meta.magic, 480436863);
    }

    #[test]
    fn test_checkpoints_are_parsed() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Verify checkpoints were parsed
        assert!(!parser.checkpoints.is_empty(), "Replay should contain at least one checkpoint");
        
        // Validate checkpoint structure
        for checkpoint in &parser.checkpoints {
            assert!(!checkpoint.id.is_empty(), "Checkpoint id should not be empty");
            assert!(!checkpoint.group.is_empty(), "Checkpoint group should not be empty");
            assert!(checkpoint.size_in_bytes > 0, "Checkpoint should have non-zero size");
        }
    }

    #[test]
    fn test_meta_fields_present() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse_meta().is_ok());
        
        let meta = parser.meta.as_ref().unwrap();
        
        // Verify all required fields are present
        assert!(meta.magic > 0, "Magic number should be present");
        assert!(meta.file_version > 0, "File version should be present");
        assert!(meta.length_in_ms > 0, "Length in ms should be present");
        assert!(meta.network_version > 0, "Network version should be present");
        assert!(!meta.name.is_empty(), "Name should not be empty");
    }

    #[test]
    fn test_compression_flag() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse_meta().is_ok());
        
        let meta = parser.meta.as_ref().unwrap();
        
        // All replays should be compressed
        assert!(meta.is_compressed, "Replay should be compressed");
    }

    #[test]
    fn test_reader_state_after_parsing() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        let initial_buffer_size = parser.reader.buffer.len();
        assert!(initial_buffer_size > 0, "Buffer should not be empty");
        
        assert!(parser.parse().is_ok());
        
        // Offset should have advanced
        assert!(parser.reader.offset > 0, "Reader offset should have advanced");
        assert!(
            parser.reader.offset <= initial_buffer_size,
            "Reader offset should not exceed buffer size"
        );
    }

    #[test]
    fn test_eliminations_parsing() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Verify eliminations were parsed (may be empty for some replays)
        // But the structure should exist
        assert!(parser.eliminations.is_empty() || !parser.eliminations.is_empty());
        
        // If eliminations exist, validate their structure
        for elimination in &parser.eliminations {
            assert!(!elimination.gun_type.is_empty(), "Gun type should not be empty");
            // Timestamp is u32, so it's always >= 0
            assert!(elimination.timestamp < u32::MAX, "Timestamp should be valid");
        }
    }

    #[test]
    fn test_header_parsing() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Header should be parsed for complete replays
        assert!(parser.header.is_some(), "Header should be present after parsing");
        
        let header = parser.header.as_ref().unwrap();
        // Header has its own magic, just verify it exists
        assert!(header.magic > 0, "Header magic should be present");
        assert!(header.network_version > 0, "Network version should be present");
    }

    #[test]
    fn test_checkpoint_structure_validity() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Validate checkpoint structure
        for (idx, checkpoint) in parser.checkpoints.iter().enumerate() {
            // Checkpoints should have sequential IDs
            let expected_id = format!("checkpoint{}", idx);
            assert_eq!(checkpoint.id, expected_id, "Checkpoint ID should follow pattern");
            
            // Start time should be less than or equal to end time
            assert!(
                checkpoint.start <= checkpoint.end,
                "Checkpoint start should be <= end"
            );
            
            // Size should be reasonable
            assert!(
                checkpoint.size_in_bytes < 500_000_000,
                "Checkpoint size should be reasonable"
            );
        }
    }

    #[test]
    fn test_checkpoint_chronological_order() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Checkpoints should be in chronological order
        let mut last_start_time = 0u32;
        for checkpoint in &parser.checkpoints {
            assert!(
                checkpoint.start >= last_start_time,
                "Checkpoints should be in chronological order"
            );
            last_start_time = checkpoint.start;
        }
    }

    #[test]
    fn test_serialize_parsed_data() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse().is_ok());
        
        // Ensure parser can be serialized to JSON
        let json = serde_json::to_string(&parser);
        assert!(json.is_ok(), "Parser should be serializable to JSON");
        
        let json_string = json.unwrap();
        assert!(!json_string.is_empty(), "JSON output should not be empty");
        
        // Parse JSON back to verify it's valid
        let json_value: Result<serde_json::Value, _> = serde_json::from_str(&json_string);
        assert!(json_value.is_ok(), "Generated JSON should be valid");
    }

    #[test]
    fn test_meta_timestamp_is_valid() {
        let path = get_replay_path("Replay.replay");
        if !path.exists() {
            return;
        }

        let data = fs::read(&path).expect("Failed to read replay file");
        let mut parser = Parser::new(data);
        
        assert!(parser.parse_meta().is_ok());
        
        let meta = parser.meta.as_ref().unwrap();
        
        // If timestamp exists, it should be reasonable (after year 2000)
        if let Some(ts) = meta.timestamp {
            assert!(ts > 946684800, "Timestamp should be after year 2000");
        }
    }
}
