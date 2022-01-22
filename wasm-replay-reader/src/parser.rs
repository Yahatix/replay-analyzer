use crate::reader::Reader;
use regex::Regex;
use serde::{Deserialize, Serialize};

pub struct Parser {
  pub reader: Reader,
  pub meta: Option<Meta>,
  pub header: Option<Header>,
  pub matchStats: Option<MatchStats>,
  pub teamMatchStats: Option<TeamMatchStats>,
  pub eliminations: Vec<Elimination>
}

#[derive(Serialize, Deserialize)]
pub struct Meta {
  pub magic: u32,
  pub fileVersion: u32,
  pub lengthInMs: u32,
  pub networkVersion: u32,
  pub changelist: u32,
  pub name: String,
  pub isLive: bool,
  pub timestamp: Option<u32>,
  pub isCompressed: bool,
  pub isEncrypted: bool
}

#[derive(Serialize, Deserialize)]
pub struct GameVersion {
  pub branch: String,
  pub patch: u16,
  pub changelist: u32,
  pub major: u32,
  pub minor: u32
}

#[derive(Serialize, Deserialize)]
pub struct Header {
  pub magic: u32,
  pub networkVersion: u32,
  pub networkChecksum: u32,
  pub engineNetworkVersion: u32,
  pub gameNetworkProtocol: u32,
  pub id: Option<String>,
  pub version: GameVersion,
  pub levelNamesAndTimes: Vec<(String, u32)>,
  pub flags: u32,
  pub gameSpecificData: Vec<String>
}

#[derive(Serialize, Deserialize)]
pub struct Player {
  pub id: String,
  pub name: String,
  pub isBot: bool
}

#[derive(Serialize, Deserialize)]
pub struct Elimination {
  pub eliminated: Player,
  pub eliminator: Player,
  pub gunType: String,
  pub isKnocked: bool,
  pub timestamp: u32
}

#[derive(Serialize, Deserialize)]
pub struct TeamMatchStats {
  pub placement: u32,
  pub totalPlayers: u32
}

#[derive(Serialize, Deserialize)]
pub struct MatchStats {
  pub accuracy: f32,
  pub assists: u32,
  pub eliminations: u32,
  pub weaponDamage: u32,
  pub otherDamage: u32,
  pub revives: u32,
  pub damageTaken: u32,
  pub damageToStructures: u32,
  pub materialsGathered: u32,
  pub materialsUsed: u32,
  pub totalTraveled: u32
}

impl Parser {
  pub fn new(path: Vec<u8>) -> Self {
    let reader = Reader::new(path.to_vec());

    return Self {
      reader,
      meta: None,
      header: None,
      matchStats: None,
      teamMatchStats: None,
      eliminations: vec![]
    }
  }

  pub fn parse(&mut self) {
    self.parse_meta();
    self.parse_chunks();
  }

  pub fn parse_meta(&mut self) {
    let magic = self.reader.read_u32();
    let file_version = self.reader.read_u32();
    let length_in_ms = self.reader.read_u32();
    let network_version = self.reader.read_u32();
    let changelist = self.reader.read_u32();
    let name = String::from(self.reader.read_string().trim_end());
    let is_live = self.reader.read_bool();
    
    let mut timestamp = None;
    if file_version >= 3 {
      timestamp = Some(((self.reader.read_u64() - 621355968000000000) / 100000) as u32);
    }

    let mut is_compressed = false;
    if file_version >= 2 {
      is_compressed = self.reader.read_bool();
    }

    let mut is_encrypted = false;
    if file_version >= 6 {
      is_encrypted = self.reader.read_bool();
      if is_encrypted {
        let key_length = self.reader.read_u32();
        self.reader.encryption_key = Some(self.reader.read_bytes(&(key_length as usize)).to_vec());
      }
    }
    
    self.meta = Some(Meta {
      magic,
      fileVersion: file_version,
      lengthInMs: length_in_ms,
      networkVersion: network_version,
      changelist,
      name,
      isLive: is_live,
      timestamp,
      isCompressed: is_compressed,
      isEncrypted: is_encrypted
    });
  }

  pub fn parse_chunks(&mut self) {
    while self.header.is_none() && self.reader.buffer.len() > self.reader.offset {
      let chunk_type = self.reader.read_u32();
      let chunk_size = self.reader.read_i32();
      let start_offset = self.reader.offset;

      if chunk_type == 0 {
        self.header = Some(self.parse_header());
        self.reader.offset = start_offset + chunk_size as usize;
      }
    }

    if self.header.is_none() {
      panic!("Header not found in replay chunks");
    }

    while self.reader.buffer.len() > self.reader.offset {
      let chunk_type = self.reader.read_u32();
      let chunk_size = self.reader.read_i32();
      let start_offset = self.reader.offset;

      match chunk_type {
        0 => { /* Header, parsed above */ },
        1 => { /* Replay Data */ },
        2 => { /* Checkpoint */ },
        3 => {
          self.parse_event();
        }
        _ => {}
      }

      self.reader.offset = start_offset + chunk_size as usize;
    }
  }

  pub fn parse_header(&mut self) -> Header {
    let magic = self.reader.read_u32();
    let network_version = self.reader.read_u32();
    let network_checksum = self.reader.read_u32();
    let engine_network_version = self.reader.read_u32();
    let game_network_protocol = self.reader.read_u32();

    let mut id: Option<String> = None;
    if network_version > 12 {
      id = Some(self.reader.read_id());
    }

    self.reader.skip(&4);
    let patch = self.reader.read_u16();
    let changelist = self.reader.read_u32();
    let branch = self.reader.read_string();
    let level_names_and_times = self.reader.read_string_u32_tuple_vec();
    let flags = self.reader.read_u32();
    let game_specific_data = self.reader.read_string_vec();

    let re = Regex::new(r"\+\+Fortnite\+Release\-(?P<major>\d+)\.(?P<minor>\d*)").unwrap();

    let version_data = re.captures(&branch).unwrap();

    return Header {
      magic,
      networkVersion: network_version,
      networkChecksum: network_checksum,
      engineNetworkVersion: engine_network_version,
      gameNetworkProtocol: game_network_protocol,
      id,
      version: GameVersion {
        branch: (*branch).to_string(),
        patch,
        changelist,
        major: version_data["major"].parse().unwrap(),
        minor: version_data["minor"].parse().unwrap()
      },
      levelNamesAndTimes: level_names_and_times,
      flags,
      gameSpecificData: game_specific_data,
    }
  }

  pub fn parse_event(&mut self) {
    self.reader.read_string();
    let group = self.reader.read_string();
    let metadata = self.reader.read_string();
    let start_time = self.reader.read_u32();
    self.reader.skip(&4);
    let length = self.reader.read_u32();

    let encrypted_buffer = self.reader.read_bytes(&(length as usize)).to_vec();
    let mut buffer_reader = self.reader.decrypt_buffer(encrypted_buffer);

    if group == "playerElim" {
      self.parse_elimination(&mut buffer_reader, start_time);
    }
    else if metadata == "AthenaMatchStats" {
      self.matchStats = Some(self.parse_match_stats(&mut buffer_reader));
    }
    else if metadata == "AthenaMatchTeamStats" {
      self.teamMatchStats = Some(self.parse_team_match_stats(&mut buffer_reader));
    }
    else if metadata == "PlayerStateEncryptionKey" {
      // ignore
    }
  }

  pub fn parse_elimination(&mut self, data: &mut Reader, timestamp: u32) {
    let header = &self.header.as_ref().unwrap();

    #[allow(unused_assignments)]
    let mut eliminated = None;
    #[allow(unused_assignments)]
    let mut eliminator = None;

    if header.engineNetworkVersion >= 11 && header.version.major >= 9 {
      data.skip(&85);
      eliminated = Some(self.parse_player(data));
      eliminator = Some(self.parse_player(data));
    }
    else {
      if header.version.major <= 4 && header.version.minor < 2 {
        data.skip(&12);
      }
      else if header.version.major == 4 && header.version.minor <= 2 {
        data.skip(&40);
      }
      else {
        data.skip(&45);
      }

      eliminated = Some(Player {
        name: String::from(""),
        id: data.read_string(),
        isBot: false
      });
      eliminator = Some(Player {
        name: String::from(""),
        id: data.read_string(),
        isBot: false
      });
    }

    let gun_type = data.read_byte();
    let knocked = data.read_bool();

    self.eliminations.push(Elimination {
      eliminated: eliminated.unwrap(),
      eliminator: eliminator.unwrap(),
      gunType: format!("{:02X?}", gun_type),
      isKnocked: knocked,
      timestamp
    });
  }

  pub fn parse_player(&mut self, data: &mut Reader) -> Player {
    let player_type = data.read_byte();
    
    return match player_type {
      3 => Player {
        name: String::from("Bot"),
        id: String::from(""),
        isBot: true
      },
      16 => Player {
        name: data.read_string(),
        id: String::from(""),
        isBot: true
      },
      _ => {
        data.skip(&1);
        Player {
          name: String::from(""),
          id: data.read_id(),
          isBot: false
        }
      }
    }
  }

  pub fn parse_team_match_stats(&mut self, data: &mut Reader) -> TeamMatchStats {
    data.skip(&4);
    let placement = data.read_u32();
    let total_players = data.read_u32();

    return TeamMatchStats {
      placement,
      totalPlayers: total_players
    }
  }

  pub fn parse_match_stats(&mut self, data: &mut Reader) -> MatchStats {
    data.skip(&4);
    let accuracy = data.read_f32();
    let assists = data.read_u32();
    let eliminations = data.read_u32();
    let weapon_damage = data.read_u32();
    let other_damage = data.read_u32();
    let revives = data.read_u32();
    let damage_taken = data.read_u32();
    let damage_to_structures = data.read_u32();
    let materials_gathered = data.read_u32();
    let materials_used = data.read_u32();
    let total_traveled = data.read_u32();

    return MatchStats {
      accuracy,
      assists,
      eliminations,
      weaponDamage: weapon_damage,
      otherDamage: other_damage,
      revives,
      damageTaken: damage_taken,
      damageToStructures: damage_to_structures,
      materialsGathered: materials_gathered,
      materialsUsed: materials_used,
      totalTraveled: total_traveled
    }
  }
}