This is a rust implementation of the ibans. 
this expects you to be running benthic_web alongside this but isn't a requirement.

Clone this repo into your opensim bin dir, and add this to the gatekepeeperservice in Robust.ini 

[GatekeeperService]
BansService = "Benthic.Bans.dll:Benthic.Bans.BenthicBansService"
BansDatabase = "/path/to/your/benthic_web.db"
