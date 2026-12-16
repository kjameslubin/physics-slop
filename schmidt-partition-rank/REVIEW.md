# Request for technical review

**Schmidt spectra and approximate (2,2)-partition rank**  
Review draft 2, 15 December 2026

The main question is whether complete Schmidt spectra determine the best approximation by a sum of products across three balanced cuts. The draft claims that the spectra suffice to vanishing fidelity error below linear rank for unitary gates. At linear rank it constructs pairs with exactly matching spectra and a persistent fidelity gap.

## Points most in need of independent assessment

1. **Threshold and separation, pages 2–8.** Does the contraction argument for truncated Schmidt sums give the claimed uniform lower bound for complex factors? Does the covering bound remain uniform on normalized sums with arbitrarily severe cancellation? Please check the multiplicities in the list corrections and the use of strict fidelity margins in the comparison of minimum ranks.
2. **Unequal registers, pages 14–16.** Please check the treatment of unnormalized outcome vectors, the soft filters at opposite corners of a contraction, and the use of separate targets for different summands in the upper bound. Is the uniform exponential estimate at a strict entropy gap valid? Does the step from fidelity to relative rank require any additional assumption at degenerate Schmidt values?
3. **Scope and prior results.** Are there existing quantitative results for (2,2)-partition rank, partition rank vectors, approximate rank or quantum marginal spectra that imply these conclusions? The current references identify related work. Priority has not been established.

## Revision record

- The proof of Corollary 3 uses Theorem 1. Its sharpness is stated after the construction in Theorem 2.
- Appendix D now maximizes over allocations of a total budget. The 1D circuit estimates continue to follow from the allocation-independent bound.
- Appendix E includes the proposed nonuniform estimate, two spectral refinements, a tensor-power theorem, and a spin application with a finite error certificate.
- The 400-word example reaches 90 percent at the upper endpoint of its proved interval. The general argument chooses different controls for a two-sided interval around any prescribed interior fidelity.
- The three-cut construction remains engineered. The two-spin example proves small advantage under its specified conditions. It does not exhibit two natural dynamics with matching spectra and separated costs.

The source bundle includes runnable tests and their outputs. They check finite identities and numerical constants. The asymptotic probability estimates and all claims of optimality require mathematical review.
