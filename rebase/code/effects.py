"""The game's particle effects (media/SfxParticles.fchunk) as readable numbers: python effects.py [part of a name]; without it the list of names.
An effect is a row of records {u32 key, u32 size, value}; the keys were given their names through 0x529840 (key -> place in memory) and the particle
functions for Lua (name -> the same place), 2026-12-28. Values that come in fours are four keys in time, their times are in the entry ...Time (0 to 1 of the life)."""
import re, struct, sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "common"))
import paths

NAME = 0xD1A0464F
KEYS = {int(k, 16): v for k, v in (w.split("=") for w in """
0d34a6e1=additionalForce dc941fba=ambientOcclusionPower dd118aaa=animateWhenResting 95563a1d=animationFrame 28ad4566=animationFrameTime
93259d1c=animationFrameVariance 6a65ada0=animationRandomStart 6b4ef24f=attachedEvent 5ea2a71e=axialBillboards 4e6ce45d=blendFunc
2f129cb1=breakoutForce 135641cc=buoyancyConstant 5f8b400b=color 4b9e305f=colorTime 6cecd55e=colorVariance
c244e909=confinement 8736add8=destBlend 462ee864=doubleDensityDt 418a21d6=doubleDensityH d883706c=doubleDensityK
6bd902aa=doubleDensityKNear 4a6b85ab=doubleDensityRho0 f9069101=elasticConstant 69f889dc=emissionBatchTime 8d594b8f=emissionRate
fe23eab7=emissionRateTime 15599b99=emissionRateVariance c9ee6d46=emissionVelocity 1393cc9f=emissionVelocityTime 76611667=emissionVelocityVariance
510b568e=emitEvenlySpaced 9d83cb86=emitterInitialLifeTime bdaab647=emitterLifeTime 9d26ad10=emitterLoopCounter 1ba66543=enableBuoyancy
fb571f44=enableCollisions b6b11bc7=enableCyclicBuffer dcb87985=enableDoubleDensity 1e0cd3f4=enableDynamicTurbulence 2bb08225=enableElasticForce
eb583460=enableEmissionInBatches 0763e5f4=enableFixedParticles 4398ab3b=enableGravity 43059739=enableImpulseExchange 6f5fcd95=enablePileUp
db8fd4c0=enablePressureAdvection b73b3f11=enableRestPositionUpdate b0cf4320=enableSplitting ec0cd01f=enableThermalExchange 8f03d4a9=enableTrails
6964babc=enableViscosity 3b65191f=enableVortexForce d1c936ec=envMapParticle 2b952e7c=globalWindFactor 22295116=gravityVector
ef3e16a4=impulseScaleFactor b2bb6011=lastParticlePosition effc64bd=litParticle 32bb820b=localWindFactor 34c4f0f4=lowResParticle
d40d63c0=materialUID c8f0f70c=minSplitMass 53338800=minSplitSize 80d05041=particleElasticity 0a73172b=particleLifeTime
7adabbfe=particleLifeTimeVariance a377013f=particleMass 6083922a=particleMassVariance 38b47e33=particleSize 1ca65dbc=particleSizeVariance
876a15c6=particleTemperature 983fbd17=particleTemperatureVariance dcf1c463=position 4f444454=positionVariance 71023b9b=pressureAdvection
1f027e7a=restArea 965c36dd=restLength fc5719fd=restSpeed b3a1b867=rotation 476e38f7=rotationTime
f72a189a=rotationVariance 13b6690b=scaleX 69800835=scaleXTime 132e082a=scaleXVariance 64b1599d=scaleY
54e02185=scaleYTime 04551c69=scaleYVariance 02c47047=shadowFactor ba0b370a=shadowRange d4c10a35=softParticle
dc1f226b=sphericalEmission 8a1ae4d3=sphericalEmissionCoords 9ddf7a45=sphericalEmissionCoordsVariance 2c8802b1=sphericalEmissionVelocity c0a893d0=sphericalEmissionVelocityVariance
84c97c4b=srcBlend 9f43d599=textureUID 47ab6c8e=thermalExchange ae77ecc6=useSphericalEmissionVelocity 9a8ad3a3=viscosityConstant
1e46ef49=visibleDistance e4c2e5bf=vortexAxis 5a6e3336=vortexAxisAttraction 784418e8=vortexCenterAttraction e6a1c0e4=vortexMaxIntensity
59e056da=vortexMaxRadius e496c14e=vortexPosition 7bb23ad9=vortexSteepness
""".split())}


def value(name, raw):
    if name.endswith("UID"): return raw.hex()
    if len(raw) % 4 or not raw: return raw
    return [i if 0 < i < 4096 else round(f, 4) for i, f in zip(struct.unpack(f"<{len(raw) // 4}I", raw), struct.unpack(f"<{len(raw) // 4}f", raw))]


def effects(data):
    """name, [(name of the setting, value)] for every effect"""
    for m in re.finditer(re.escape(struct.pack("<II", NAME, 0x15)), data):
        o = m.start(); title = data[o + 8:o + 29].split(b"\0")[0].decode("latin1"); o += 29; out = []
        while o + 8 <= len(data):
            key, size = struct.unpack_from("<II", data, o)
            if key == NAME or size > 0x100 or not size: break
            name = KEYS.get(key, f"{key:08x}"); out.append((name, value(name, data[o + 8:o + 8 + size]))); o += 8 + size
        yield title, out


if __name__ == "__main__":
    want = sys.argv[1] if len(sys.argv) > 1 else None; found = 0
    for title, all in effects((paths.GAME / "media" / "SfxParticles.fchunk").read_bytes()):
        found += 1
        if want is None: print(title, len(all))
        elif want.lower() in title.lower(): print(title); [print("   ", k, v) for k, v in all]
    if not found: sys.exit("no effect was found in the file")
