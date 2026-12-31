"""Generate the game's German voices offline with MLX Audio on Apple Silicon.

Only the public script and fictional voice descriptions are inputs. Personal
takes are handled separately by the game and never passed to the model.
"""
import argparse
import os
from pathlib import Path
import re
import tempfile

os.environ["HF_HUB_OFFLINE"] = "1"
os.environ["HF_HUB_DISABLE_TELEMETRY"] = "1"

import mlx.core as mx
from mlx_audio.tts.utils import load_model
import numpy as np
import soundfile as sf

ROOT = Path(__file__).resolve().parents[1]
LAB = ROOT / "target" / "voice-lab"
# mlx-community/Qwen3-TTS-12Hz-1.7B-VoiceDesign-8bit, mlx-audio 0.6.13
REVISION = "f90d617701d9f7f4ca499291e0b57f2b3c2fd2ee"
STYLES = {
    "Ina": ("Eine kleine, freundliche Igeldame aus einem deutschen Kinderhörspiel, mit warmer, samtiger, ein wenig verschlafener Stimme. Liebevoll und neugierig, sanftes Staunen, natürliche mittlere Tonhöhe, klares Hochdeutsch, kleine Pausen. Nah und deutlich aufgenommen.", 42),
    "Guide": (
        "A warm adult woman in her thirties, speaking native German from northern "
        "Germany, soft and natural, like a caring mother telling a bedtime story. "
        "Calm, kind, a gentle smile and a curious, playful intonation. Studio quality.",
        51,
    ),
    "Leonie": (
        "Ein achtjähriges Mädchen spricht ganz natürliches Hochdeutsch. Eine warme, "
        "weiche Kinderstimme in mittlerer Tonlage, entspannt und ruhig, mit einem "
        "kleinen Lächeln. Deutliche, liebevolle Aussprache, wie beim Spielen im "
        "Kinderzimmer. Saubere Studioaufnahme.",
        217,
    ),
    "Luna": (
        "A witty old lady in her seventies, native German speaker, a beloved grandmotherly "
        "professor in a children's audio play. Low, warm, slightly husky and weathered alto "
        "voice, dry deadpan humour, lively and mischievous but kind. Clear standard German, "
        "short pauses between sentences. Studio quality.",
        1,
    ),
}
# The model finds a slightly different voice for every text. These seeds hit the
# one the speaker already has. Compare pitch and timbre before changing them.
SEEDS = {"inaGarden": 51, "playChild": 235, "countIna": 63, "hideIna": 48, "foundIna": 48, "giggleIna": 43, "tagIna": 58, "tagInaTwo": 50,
         "heartIna": 46, "missingIna": 51, "heartChild": 51, "heartGuide": 44, "woodGuide": 42,
         "owlIna": 45, "owlGuide": 44,
         "riddleIna": 50, "riddleInaTwo": 48, "riddleInaThree": 58}
# Keep the introductory sentences as context in each take. Cut points are
# seconds in the auditioned recordings. Listen again after regenerating.
GROUPS = {
    "portalGuide": (["FollowFips","Tunnel","Chapter","BackGarden"], [0,1.93,3.88,7.02,8.88]),
    "portalIna": (["Invite","Island","Bud"], [0,3.72,5.72,7.68]),
    "portalHelp": (["EnterArch","WakeTree","AtTree"], [0,2.52,5.38,7.84]),
    "rescueGuide": (["Birdhouse","BubbleWave","PondGlide","Trio"], [0,2.61,4.91,7.24,9.6]),
    "rescueIna": (["Fips","Blubbi","Button","Apple"], [0,2.76,6.17,8.04,10.48]),
    "gardenFlight": (["Bloom","Leap","Float","Dive","Slam"], [0,1.98,4.06,5.74,7.72,9.2]),
    "gardenTogether": (["Peek","Hats","Tea","Together","Charge"], [0,2.77,5.16,8.35,11.02,14.48]),
    "inaGarden": (["Whoosh","Cloud","Pop","Found","Carrot"], [0,2.28,4.18,6.69,9.03,11.36]),
    "inaGardenTwo": (["Fancy","Cheers","Seven","Song"], [0,3.15,4.64,6.4,8.72]),
    "flowerCall": (["PetalCall","PetalReply","PetalHigh"], [0,0.9,2.42,3.6]),
    "builder": (["Find","Follow","TakeBlock","Stack","Build","Touch"], [0,1.52,3.8,5.55,7.27,10.36,12.64]),
    "magicHints": (["Find","Follow","Explore","Magic","Fly","PlayRoom"], [0,1.34,2.96,5.48,6.91,11,12.48]),
    "storyGuide": (["Find","Follow","Glow","Within","Stir"], [0,1.35,3.62,5.55,8.2,10.48]),
    "storyChild": (["Love","Missed","Listen","Talk"], [0,1.25,3.14,5.93,7.2]),
    "storyIna": (["Sneeze","Name","Really","Wish","Hold","LoveToo"], [0,0.87,2.24,4.52,7.3,9.42,10.88]),
    "gardenVoice": (["Find", "Follow", "Den", "Home", "Tree", "Caps", "Gem"],
                    [0, 1.4, 3.35, 5.12, 7.24, 9.6, 13.1, 15.43]),
    "cuddleSoft": (["Love","Soft","Tight","Pair"], [0,1.7,4.6,7.3,9.84]),
    "cuddleFun": (["Love","Tickle","Best","Nose","Attack"], [0,1.7,4.7,6.77,9.87,11.76]),
    "playChild": (["Love","FoundIna","FoundInaToo","GotIna","Coming"], [0,1.23,2.9,5.65,6.9,8.24]),
    "countChild": (["Love","One","Two","Three","Four","Five"], [0,1.3,2.4,3.5,4.7,5.8,6.8]),
    "countIna": (["InaOne","InaTwo","InaThree","InaFour","InaFive"], [0,1.45,3.5,5.3,7.3,9.12]),
    "hideIna": (["HideInvite","CountInvite","InaComing","NotHere","WhereIs"], [0,3.0,6.5,8.18,10.05,13.28]),
    "foundIna": (["InaFound","InaFoundToo","HereYouAre","HereYouAreToo","Giggle"], [0,2.42,4.65,6.65,8.95,10.24]),
    "giggleIna": (["CatchMe","Giggle","CatchMeToo"], [0,2.3,3.6,6.48]),
    "tagIna": (["CatchMe","CatchMeToo","Tired","InaCaught","InaRuns"], [0,1.65,3.58,5.5,7.66,10.72]),
    "tagInaTwo": (["Nearly","Safe","GotLeonie","TooFast","Again","AgainToo"], [0,1.08,2.88,4.65,6.7,8.2,9.76]),
    "playGuide": (["Find","Follow","SeekIna","HidePlace","CatchIna","RunAway"], [0,1.2,3.07,5.04,7.9,9.45,11.6]),
    "missingIna": (["Missing","FipsHouse","SleepyBud","HillBreathes"], [0,1.36,4.94,7.44,9.28]),
    "heartIna": (["Missing","FipsHouse","SleepyBud","HillBreathes"], [0,1.34,4.02,7.11,9.36]),
    "heartChild": (["Love","TalkToo","Hush"], [0,1.0,2.5,4.56]),
    "heartGuide": (["Find","Follow","ClimbUp","GlimmerBud","WoodGate","IntoWood","WarmWind"],
                   [0,1.17,2.93,4.83,8.0,10.01,12.08,14.56]),
    "woodGuide": (["Find","Follow","Clearing","WhatHill","WakeFlowers","AllAwake","WayBack"],
                  [0,1.36,3.18,5.39,7.44,9.71,12.17,14.88]),
    "owlIna": (["Missing","OwlBlinked","OwlLives"], [0,2.57,6.6,9.84]),
    "owlGuide": (["Find","Follow","WakeOwl"], [0,1.2,3.2,5.44]),
    "riddleIna": (["Missing","HideToday","RiddleBedroom","RiddleHall","RiddleLounge"], [0,2.0,5.56,7.76,10.24,12.88]),
    "riddleInaTwo": (["Missing","RiddleKitchen","RiddleParents","RiddleBath","RiddleGuest"], [0,1.9,4.1,7.15,9.26,11.76]),
    "riddleInaThree": (["Missing","RiddlePantry","RiddleEntry","RiddleGarden","RiddlePlayground"], [0,1.6,3.8,5.5,7.55,9.04]),
    # All of Luna's sentences come from one take, so she always has the same voice.
    "luna": (["Yarn","Professor","NotMe","SixBoughs","Somebody","GoldenWay","TwiceFloat"],
             [0,2.03,5.73,7.41,11.31,15.54,18.6,21.28]),
    "leonie": (["Love", "Missed", "Higher", "Whee"], [0, 2.00, 3.80, 4.94, 5.76]),
    "guideA": (["Find", "Follow", "Bed", "Tent", "Choose", "PickUp", "Cuddle", "CuddleIna"],
               [0, 1.68, 3.8, 6.21, 8.52, 10.36, 11.86, 13.43, 15.04]),
    "guideB": (["Find", "Follow", "Cat", "Door", "BedIna", "FloorIna", "Garden"],
               [0, 1.63, 4.85, 7.36, 9.94, 12.35, 15.16, 16.8]),
    "guideC": (["Find", "Follow", "Bounce", "Slide", "Up", "Down", "Climb", "Garden"],
               [0, 1.26, 3.21, 4.52, 5.55, 6.74, 8, 10.15, 11.36]),
}

# A name in several groups belongs to the last one, except for these.
BETTER = {"Missing": "missingIna"}


def spoken_text(name, text):
    # A full stop gives the two hugs a softer ending. Keep the on-screen text.
    if name in ("Love", "Missed"):
        return text.removesuffix("!") + "."
    if text.endswith(("!", "?", ".")):
        return text
    return text + ("!" if name == "Garden" else ".")


def generate(model, text, speaker, group):
    style, seed = STYLES[speaker]
    mx.random.seed(SEEDS.get(group, seed))
    take = next(model.generate_voice_design(
        text=text, language="German", instruct=style, temperature=0.68,
        max_tokens=420 if speaker == "Luna" else 290 if speaker != "Leonie" or group.startswith(("cuddle", "play", "count", "heart")) else 125, verbose=False,
    ))
    return np.asarray(take.audio).reshape(-1), take.sample_rate


def save(folder, name, text, samples, hz):
    active = np.flatnonzero(abs(samples) > 0.003)
    if active.size == 0:
        raise ValueError(f"{name} has no audible samples")
    samples = samples[max(0, active[0] - hz // 25):active[-1] + hz // 9].copy()
    samples *= min(0.82 / abs(samples).max(), 0.112 / np.sqrt(np.mean(samples**2)))
    samples[-(hz // 60):] *= np.linspace(1, 0, hz // 60)
    ogg = folder / f"{name}.ogg"
    sf.write(ogg, samples, hz, subtype="VORBIS")
    data, _ = sf.read(ogg)
    if len(data) < hz // 5 or abs(data).max() >= 1:
        raise ValueError(f"Check {name} for clipping or silence")
    print(f"{name:12s} {len(data) / hz:.2f}s  {text}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", type=Path, default=LAB / "model")
    parser.add_argument("--out", type=Path, default=LAB / "review")
    parser.add_argument("--only", nargs="+", choices=GROUPS, default=list(GROUPS), metavar="GROUP")
    args = parser.parse_args()
    source = (ROOT / "src" / "voice.rs").read_text()
    lines = re.findall(r'^\s*(\w+), (Guide|Leonie|Ina|Luna), "([^"]+)";', source, re.M)
    words = {name: text for name, _, text in lines}
    speakers = {name: speaker for name, speaker, _ in lines}
    groups = {name: group for group, (names, _) in GROUPS.items() for name in names} | BETTER
    if not lines or len(words) != len(lines) or set(groups) != set(words):
        raise ValueError("Check the dialogue groups against src/voice.rs")
    if not args.model.is_dir():
        parser.error("Download the model first. See README.md.")
    model = load_model(str(args.model))
    args.out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.out) as work:
        for group in args.only:
            names, cuts = GROUPS[group]
            roles = {speakers[name] for name in names}
            if len(roles) != 1:
                raise ValueError(f"{group} must contain a single speaker")
            text = " ".join(spoken_text(name, words[name]) for name in names)
            # Preserve the final phrase of the auditioned take for the same prosody.
            # Only the preceding lines are used in the current game.
            duration = cuts[-1]
            if group == "gardenVoice":
                text += " Herzstein anschauen."
                duration = 17.36
            data, hz = generate(model, text, roles.pop(), group)
            sf.write(args.out / f"{group}.wav", data, hz)
            if abs(len(data) / hz - duration) > 0.1:
                raise ValueError(f"Review {group}.wav and adjust cut points")
            for name, start, end in zip(names, cuts[:-1], cuts[1:], strict=True):
                if groups[name] == group:
                    save(Path(work), name, words[name], data[round(start*hz):round(end*hz)], hz)
        for clip in Path(work).glob("*.ogg"):
            clip.replace(args.out / clip.name)


if __name__ == "__main__":
    main()
