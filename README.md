<h1 align="center">Siemens Simcenter Nx Nastran - Finite Element Solver on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-8957e5?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Siemens Simcenter Nx Nastran - FE solver, structural analysis, nonlinear simulation, dynamic response</i></p>

<p align="center"><img src="./assets/cover.png" alt="Siemens Simcenter Nx Nastran on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Install Now</h2>

<p align="center">
  <a href="https://mariojenkins01.github.io/siemens-simcenter-nx-nastran/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## In 60 seconds

* It is Siemens' finite element solver for structural analysis, with linear and nonlinear solving in one environment.
* On day one you open a model, assign a load case, and submit it to the solver.
* After you press Solve, the run completes and results land in the results set for review.
​
## First 3 clicks

1. Click File > Open and select an .sim or NX part file from the samples folder.
2. Click the Solution node in the Simulation Navigator and pick a solution type such as SOL 101 or SOL 103.
3. Click Solve in the Simulation toolbar and press OK in the Solve dialog to start the run.
​
## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New simulation file |
| Ctrl+O | Open model or simulation |
| Ctrl+S | Save the current file |
| Ctrl+Shift+S | Save As |
| F5 | Refresh the Simulation Navigator |
| Ctrl+F | Open the Find dialog |
| Ctrl+M | Send model to solver |
| Ctrl+R | Review results in post-processing |
| Ctrl+Shift+R | Reset results display |
| F1 | Open context help |

## Next steps

* **Set the solver scratch folder** - point the scratch directory to a fast local disk before running large models.
* **Build a second solution** - duplicate the solution node to compare linear versus nonlinear behavior on the same geometry.
* **Tune output requests** - edit which result quantities and formats get written, so post-processing files stay small.

## FAQ

### Can Nx Nastran run without NX open on the desktop?

Yes. The solver runs standalone from a command prompt or the Solve dialog, so batch submissions and scripted runs work without the NX graphical interface loaded.

### Where do solver output files go after a run completes?

Output goes to the working directory set on the solution, typically the .f06, .op2, and log files. Point that directory at a local drive you can browse easily.

### Why does a run stop early with a fatal error in the .f06 file?

Most early stops come from constraint problems or a missing material property. Open the .f06 and read the fatal message line first, it names the offending card or grid.

## Notes

NX, Simcenter, and Nastran are trademarks of Siemens and its affiliates. This page is an unofficial quick-start reference and is not published or endorsed by Siemens.

<!-- m:1bdcd26382 -->

