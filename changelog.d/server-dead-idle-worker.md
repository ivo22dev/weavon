### Fixed

- `weavon server` starts a new worker for a conversion when each idle worker has ended, for example after a kill by the system. Before, the conversion failed with status 500.
