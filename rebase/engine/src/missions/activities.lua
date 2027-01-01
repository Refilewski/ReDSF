-- Metadata only. Loading a playable card belongs to its private session.
function activity_places()
  local out = {}
  for _, kind in ipairs { "Checkpoints", "Smash" } do
    for n, place in ipairs(activitiesLookupTable.stunt[kind]) do
      local network = assert(cards.ReverseMissionNetworkLookup[place.ID], "activity network ID")
      local info = assert(missionInfo[network], "activity preview")
      local c = assert(previewCameras.Activities[place.ID], "activity camera")
      local p, a, b = place.position, c.lookFrom, c.lookAt
      out[#out+1] = { n, network, p.x, p.y, p.z, place.heading, info.challengeTitle,
          info.description, progressionSystem.getChallengeWillpowerReward(place.ID) or 0,
          a.x, a.y, a.z, b.x, b.y, b.z, c.fov, kind }
    end
  end
  return out
end
