<h1 align="center">Delftship - Ship Hull Modeling and Hydrostatics on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Delftship - ship design software, hull modeling, stability calculations, resistance prediction</i></p>

<p align="center"><img src="./assets/cover.png" alt="Delftship on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://coolonline2008.github.io/delftship/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Delftship

Delftship is a naval architecture package from Delftship B.V. for Windows that combines hull surface modeling, hydrostatic and stability calculations, and resistance prediction in one workspace. It is used by naval architects, boat designers, and students to develop and evaluate hull forms.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.1 capable, 1280x800 | Discrete GPU, 1920x1080 |
| Storage | 500 MB free | 2 GB free SSD |
| Model size | Hulls under 50 control faces | Large multihull surfaces with subdivided control net |

## Recipes

### Recipe 1: Create a hull surface from a control net

Start a new model and shape the basic hull using control points.
​
1. Choose **File > New** and select the metric or imperial template.
2. Use the **Add Longitudinal** and **Add Transverse** tools to create a control net of rows and columns.
3. Drag control points in the perspective viewport, or type coordinates in the **Point Properties** panel.
4. Press **Subdivide** to refine the surface and check fairness in the rendered view.

**Gotcha:** Control faces must stay four-sided; adding a triangular face breaks subdivision and produces a warped surface.

### Recipe 2: Run a hydrostatics calculation

Get displacement, waterplane area, and coefficients for a loaded hull.
​
1. Open **Calculations > Hydrostatics**.
2. Set the design waterline (DWL) or let the tool solve for it from a target displacement.
3. Click **Calculate** and read displacement, LCB, LCF, and block coefficient in the results grid.
4. Use **Export** to save the report as a text or CSV file.

**Gotcha:** Hydrostatics only uses the portion of the surface below the DWL, so any gaps in the hull at the waterline skew every result.

### Recipe 3: Check intact stability with a GZ curve

Produce a righting arm curve for a defined loading condition.

1. Open **Calculations > Stability** and load a loading condition or enter the center of gravity manually.
2. Set the heel angle range, typically 0 to 90 degrees in 5 degree steps.
3. Run the calculation and plot the **GZ curve** in the results window.
4. Check the maximum GZ, its angle, and the vanishing angle against your regulatory criteria.

**Gotcha:** Stability depends on the loaded KG, not the bare hull, so verify the mass and CG before trusting the curve.

### Recipe 4: Predict resistance at design speed

Estimate hull resistance using the built-in resistance methods.

1. Open **Calculations > Resistance**.
2. Select the method, such as Delft series or Holtrop, and enter design speed, LWL, and displacement.
3. Add wetted surface and form coefficients from the hydrostatics results if the method requires them.
4. Run the prediction and read the resistance and effective power against speed.

**Gotcha:** Methods are validated over specific Froude number and hull form ranges; results outside those ranges are indicative only.

### Recipe 5: Import a hull from an IGES file

Bring in an existing surface to calculate on or compare.

1. Choose **File > Import** and pick the IGES or DXF file.
2. In the import dialog, map tolerance and units, then confirm.
3. Inspect the imported surface for holes using **Tools > Check Surface**.
4. Repair separate patches with **Stitch** or **Merge** before running any calculation.

**Gotcha:** IGES files carry no units by default, so pick the correct unit on import or every length will be off by a factor.

### Recipe 6: Export a lines plan and offsets table

Deliver the drawing set and offset data for a hull.

1. Open **File > Export > Lines Plan** and choose the view arrangement.
2. Set scale, station spacing, and buttock and waterline intervals.
3. Export to DXF for drafting or PDF for review.
4. Use **Export > Offsets Table** to generate the numeric station table for the loft.

**Gotcha:** Offsets are taken from the calculated surface, so run **Subdivide** and a surface check first or the table will follow a coarse net.

## FAQ

### How do I lock the design waterline so it does not shift during edits?

Type the DWL value in the hydrostatics input and set the solver to fixed draft rather than displacement. With a target displacement the waterline moves every time you edit the hull.

### Why does my subdivided surface look lumpy after moving points?

Most lumps come from uneven control point spacing or a stray point pulled far out of plane. Select the region and use the fairness tools, then re-subdivide.

### Can I model a multihull in a single file?

Yes. Each demihull is a separate surface in the same model, but run hydrostatics on the combined set only after confirming the transverse spacing in the plan view.

### Does the stability module handle downflooding points?

You can enter openings such as deck edges and vents in the stability input. The GZ curve then terminates at the angle where the first opening immerses.

## Notes

Delftship is a product of Delftship B.V. Windows is a trademark of Microsoft Corporation. All product names and trademarks referenced here belong to their respective owners. Interface labels and menu paths can differ between Delftship versions.

<!-- m:3a20c44113 -->
