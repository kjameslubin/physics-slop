"""Generate projections in a separate process before loading any model weights."""
from lm import ROOT,np
for seed in (47,65119):
    w=np.linalg.qr(np.random.default_rng(seed).normal(size=(576,384)))[0].T.astype('f')
    assert np.max(abs(w@w.T-np.eye(384)))<2e-5
    np.save(ROOT/f'projection-{seed}.npy',w)
