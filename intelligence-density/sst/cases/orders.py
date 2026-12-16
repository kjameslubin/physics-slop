"""A balanced shipping rule, chosen without model scores or singular vectors."""
import numpy as np

BAYS = {"blue":" C", "red":" A", "yellow":" D", "green":" B"}
FORMS = (
    "Order {n}: {c} {item}. Bay:",
    "Route {c} {item} #{n} to bay:",
    "Item {n} | {item} | {c} | Bay:",
    "{item} / {c} / {n} / Bay:",
)
ITEMS = dict(
    train="coat pen bowl plate folder bottle chair bag shirt hat pillow cable box shelf radio lamp clock brush sock shoe blanket rope towel button suitcase mat board bin tent jacket card band ring glove phone camera table book desk mug".split(),
    dev="cup belt basket scarf watch crate cushion ball".split(),
    test="mirror carpet bucket notebook spoon wallet sheet vase jar rug hanger ribbon curtain tray dresser cap".split(),
)
DEV_TEXT = [
    "The narrow path led to a group of houses on the hill.",
    "Wet soil holds more water than the same volume of dry sand.",
    "She looked at the map and chose the shortest route.",
    "A smooth surface will reflect light in a predictable direction.",
    "The manager asked for a written account of the meeting.",
    "A straight line is the shortest path between two points in a plane.",
]


def orders(repeat=False):
    rng=np.random.default_rng(7320 if repeat else 7319)
    ids=iter(rng.permutation(np.arange(100,1000)))
    rows={}
    for split,batches in (("train",36),("dev",4),("test",8)):
        rows[split]=[]
        for _ in range(batches):
            a=[]
            for form in FORMS:
                for c,code in BAYS.items():
                    if repeat:
                        code=" "+"BCDA"["ABCD".index(code[-1])]
                    a.append((form.format(n=next(ids),c=c,item=rng.choice(ITEMS[split])),code))
            rng.shuffle(a)
            rows[split].extend(a)
    assert len(set(q for group in rows.values() for q,_ in group))==768
    assert sum(map(len,ITEMS.values()))==len(set().union(*ITEMS.values()))
    return rows
