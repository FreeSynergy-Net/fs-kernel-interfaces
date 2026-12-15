# Open work: fs-kernel-weather-source

- [ ] Trait review by the advisors (level 3) before any adapter is built on it.
- [ ] First adapter: a source over the MET Norway locationforecast service, running the kit with recorded answers (own repo).
- [ ] Decide whether observations of the past are a second trait or a method here (see the question list of the first package).
- [ ] Catalog entry for the quantity names and their units (the vocabulary of the first source) as shared data.
- [ ] Release: tag together with the next additive interfaces version; the crate is `publish = ["freesynergy"]`.
- [ ] The grid a program uses is data of the weather module's settings catalog; this crate only holds the 0.01 degree floor.
- [ ] The attribution depends on the license crate, which waits to be published with the next interfaces release; this crate cannot be published before it.
