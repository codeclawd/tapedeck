"""2026-11-28: autoplay stayed at 1-2 s on every call for the same song, because Spotify and SoundCloud were asked
again each time. Their answers are kept now; a service that failed or ran out of time is asked again next time."""
from tapedeck import outside

SEED = {"title": "Song", "artists": ["Artist"]}


class Counting:
    name = "spotify"

    def __init__(self, fail=False):
        self.calls, self.fail = 0, fail

    def similar(self, seed):
        self.calls += 1
        if self.fail:
            raise RuntimeError("down")
        from tapedeck.models import Track
        return [Track(title=f"Next {self.calls}", artists=["B"])]


def test_the_same_seed_asks_each_service_once():
    s = Counting()
    src = outside.Sources([s])
    first = src.similar(SEED)
    again = src.similar({"title": "song ", "artists": ["ARTIST"]})  # same song, other spelling
    assert first["spotify"][0]["title"] == "Next 1"
    assert again == first and s.calls == 1


def test_a_failed_answer_is_not_kept():
    bad, good = Counting(fail=True), Counting()
    good.name = "soundcloud"
    src = outside.Sources([bad, good])
    assert "spotify" not in src.similar(SEED)
    src.similar(SEED)
    assert bad.calls == 2 and good.calls == 2  # the partial answer was not kept, so both are asked again


def test_answers_expire(monkeypatch):
    s = Counting()
    src = outside.Sources([s], ttl=60)
    src.similar(SEED)
    now = outside.time.monotonic()
    monkeypatch.setattr(outside.time, "monotonic", lambda: now + 61)
    assert src.similar(SEED)["spotify"][0]["title"] == "Next 2"


def test_a_caller_changing_its_copy_does_not_change_the_kept_answer():
    src = outside.Sources([Counting()])
    got = src.similar(SEED)["spotify"][0]
    got["title"] = "changed"
    got["artists"].append("Someone else")
    kept = src.similar(SEED)["spotify"][0]
    assert kept["title"] == "Next 1" and kept["artists"] == ["B"]


def test_norm_remembers_strings_it_has_folded():
    """2026-11-28: re-folding the same titles was ~80% of a warm autoplay."""
    from tapedeck.match import norm
    first = norm("Été du Nord (Remastered 2026) ")
    hits = norm.cache_info().hits
    assert norm("Été du Nord (Remastered 2026) ") == first == "ete du nord"
    assert norm.cache_info().hits == hits + 1
