# compatibility

maps `infrahub` releases to the Infrahub upstream versions they are tested against.
the integration CI pins to a specific patch release; compatibility across the minor
series is inferred from the absence of breaking api changes in that range.

| infrahub | infrahub upstream | notes                                |
|----------|-------------------|--------------------------------------|
| main     | 1.12.x            | CI pinned to v1.12.7                 |
| 0.7.1    | 1.12.x            | CI pinned to v1.12.7                 |
| 0.7.0    | 1.11.x            | CI pinned to v1.11.12                |
| 0.6.0    | 1.11.x            | CI pinned to v1.11.12                |
| 0.5.1    | 1.11.x            | CI pinned to v1.11.7                 |
| 0.5.0    | 1.11.x            | CI pinned to v1.11.5                 |
| 0.4.5    | 1.11.x            | CI pinned to v1.11.4                 |
| 0.4.4    | 1.11.x            | CI pinned to v1.11.2                 |
| 0.4.3    | 1.10.x            | CI pinned to v1.10.6                 |
| 0.4.2    | 1.10.x            | CI pinned to v1.10.0                 |
| 0.4.1    | 1.9.x             | CI pinned to v1.9.8                  |
| 0.4.0    | 1.9.x             | CI pinned to v1.9.6                  |
| 0.3.0    | 1.9.x             | CI pinned to v1.9.3                  |
| 0.2.1    | 1.8.x             | CI pinned to v1.8.5                  |
| 0.2.0    | 1.8.x             | CI pinned to v1.8.2                  |
| 0.1.x    | 1.1.x             | no integration CI yet                |

older client releases have not been retroactively tested.

the authoritative pin lives in `.github/workflows/integration.yml`. update the
`main` row when the pin changes; rename it to the released version when a
release is cut, then start a fresh `main` row.
