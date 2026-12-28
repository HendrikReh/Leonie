"""Spielt das gemeinsame Thema mit ACE-Step 1.5 in verschiedenen Klangfarben ein, lokal auf dem Mac.

Aufruf mit der Umgebung aus target/musik-labor (siehe README):
    python tools/make_music.py <zielordner> [fassung ...]

Die Melodie kommt aus thema.py. Jede Aufnahme wird gegen das Thema gemessen,
denn schön klingen kann sie nur, wenn die Melodie noch da ist.

    python tools/make_music.py fertig <ordner mit roh>
schneidet die in PICKS gewählten Aufnahmen zu und schreibt sie nach assets/music."""

import json
import os
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
LAB = ROOT / "target" / "musik-labor"
os.environ.setdefault("ACESTEP_CHECKPOINTS_DIR", str(LAB / "ace" / "checkpoints"))
os.environ.setdefault("HF_HUB_OFFLINE", "1")
os.environ.setdefault("TOKENIZERS_PARALLELISM", "false")
sys.path[:0] = [str(ROOT / "tools"), str(LAB / "ace")]

import numpy as np
import soundfile as sf

import klang as k
import thema

REST = "real acoustic orchestra, children's film score, instrumental, no vocals"
# Vorlage: Melodieinstrument, Begleitung, Tempo, Halbtöne ab F-Dur. Dann die Beschreibung.
STYLES = {
    "titel": (
        k.flute,
        thema.ensemble,
        92,
        0,
        "whimsical storybook chamber orchestra, solo wooden flute and clarinet playing the melody, legato string section, "
        "pizzicato double bass, light harp, real acoustic orchestra, warm, curious, gentle, children's film score, instrumental, no vocals",
    ),
    "zimmer": (
        thema.doubled,
        thema.lullaby,
        80,
        0,
        "quiet cozy storybook lullaby, solo wooden flute melody, soft music box, warm muted strings, felt piano, "
        "tender, calm, intimate children's room, no drums, " + REST,
    ),
    "wohnung": (
        k.flute,
        thema.household,
        92,
        -5,
        "cheerful storybook chamber orchestra at home on a sunny morning, solo wooden flute and clarinet playing the melody, "
        "pizzicato strings, legato string section, light harp, real acoustic orchestra, warm, cosy, happy, children's film score, instrumental, no vocals",
    ),
    "garten": (
        k.flute,
        thema.meadow,
        92,
        2,
        "airy storybook pastoral, solo wooden flute melody, flowing harp arpeggios, warm legato strings, soft oboe answers, "
        "spring garden, fresh, open, gentle breeze, no drums, " + REST,
    ),
    "insel": (
        k.flute,
        thema.stars,
        74,
        -3,
        "floating dreamy storybook night music, distant solo flute melody, shimmering celesta, wide soft string pads, harp, "
        "stars, wonder, slow, magical, no drums, " + REST,
    ),
}
KEYS = {0: "F major", 2: "G major", -3: "D major", -5: "C major"}
SEEDS = [71, 139, 142, 11, 58, 203, 227, 23]


def follow(x, bpm, shift):
    """How well the recording follows the theme, 0 to 1"""
    cells = thema.fingerprint(x, bpm, shift)
    goal = thema.target(shift)[: len(cells)]
    return float((cells * goal).sum(1).mean())


# Name im Spiel: die beiden gewählten Aufnahmen
PICKS = {
    "Title": ["titel-71", "titel-139"],
    "Room": ["zimmer-58", "zimmer-139"],
    "Home": ["wohnung-58", "wohnung-142"],
    "Garden": ["garten-58", "garten-139"],
    "Island": ["insel-142", "insel-139"],
}


def master(raw):
    """Trim, soften the end and bring to the loudness of the voices"""
    x, rate = sf.read(raw)
    assert rate == k.RATE
    x = x.T - x.T.mean(axis=1, keepdims=True)
    quiet = 10 ** ((k.loudness(x) - 32) / 20)
    loud = np.where(np.sqrt(np.convolve((x**2).mean(axis=0), np.ones(2400) / 2400, "same")) > quiet)[0]
    x = x[:, max(loud[0] - 1200, 0) : loud[-1] + 12000].copy()
    head, tail = int(0.02 * rate), int(1.6 * rate)
    x[:, :head] *= np.linspace(0, 1, head)
    x[:, -tail:] *= np.cos(np.linspace(0, np.pi / 2, tail)) ** 2
    x *= 10 ** ((-19 - k.loudness(x)) / 20)
    assert np.abs(x).max() < 0.95, raw
    return x


def export(folder):
    out = ROOT / "assets" / "music"
    out.mkdir(parents=True, exist_ok=True)
    for name, takes in PICKS.items():
        for i, take in enumerate(takes, 1):
            x = master(folder / "roh" / f"{take}.wav")
            file = out / f"{name}{i}.ogg"
            # libsndfile overflows its stack on long Vorbis files written in one piece.
            with sf.SoundFile(file, "w", k.RATE, 2, format="OGG", subtype="VORBIS", compression_level=0.6) as f:
                for start in range(0, x.shape[1], k.RATE):
                    f.write(x[:, start : start + k.RATE].T)
            print(f"{file.name:12} {take:14} {x.shape[1] / k.RATE:5.1f} s {k.loudness(x):6.1f} LUFS Spitze {np.abs(x).max():.2f} {file.stat().st_size // 1000} kB")


def main():
    if sys.argv[1] == "fertig":
        return export(pathlib.Path(sys.argv[2]))
    from acestep.handler import AceStepHandler
    from acestep.inference import GenerationConfig, GenerationParams, generate_music

    out = pathlib.Path(sys.argv[1]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    # ACE-Step writes its small cache into the working directory.
    os.chdir(LAB)
    dit = AceStepHandler()
    status, ready = dit.initialize_service(
        project_root=str(LAB / "ace"), config_path="acestep-v15-turbo", device="auto", prefer_source="huggingface"
    )
    assert ready, status
    results = []
    for style in sys.argv[2:] or STYLES:
        lead, backing, bpm, shift, caption = STYLES[style]
        model = out / f"vorlage-{style}.wav"
        x = thema.template(lead, backing, bpm, shift)
        sf.write(model, x.T, k.RATE)
        params = GenerationParams(
            task_type="cover",
            src_audio=str(model),
            caption=caption,
            lyrics="[Instrumental]",
            instrumental=True,
            bpm=bpm,
            keyscale=KEYS[shift],
            timesignature="4",
            duration=x.shape[1] / k.RATE,
            inference_steps=8,
            shift=3.0,
            audio_cover_strength=1.0,
            thinking=False,
        )
        config = GenerationConfig(batch_size=1, use_random_seed=False, audio_format="wav")
        for seed in SEEDS:
            file = out / "roh" / f"{style}-{seed}.wav"
            if not file.exists():
                config.seeds = [seed]
                result = generate_music(dit, None, params, config, save_dir=str(out / "roh"))
                assert result.success, result.error
                pathlib.Path(result.audios[0]["path"]).rename(file)
            y, rate = sf.read(file)
            assert rate == k.RATE
            results.append(dict(name=file.stem, fit=round(follow(y.T, bpm, shift), 3), template=round(follow(x, bpm, shift), 3), lufs=round(float(k.level(y.T)), 1)))
            print(results[-1], flush=True)
    (out / f"messung-{'-'.join(sys.argv[2:]) or 'alle'}.json").write_text(json.dumps(results, indent=1))


if __name__ == "__main__":
    main()
