"""
Plot DEM silo results: F_max vs time, highest_y vs time, KE vs time.
Friction vs frictionless comparison.
"""
import csv, os
import matplotlib.pyplot as plt
import numpy as np

DATA = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def load(fname):
    rows = []
    with open(os.path.join(DATA, fname)) as f:
        for row in csv.DictReader(f):
            rows.append({k: float(v) for k, v in row.items()})
    return rows

fr  = load("output_dem_friction.csv")
nfr = load("output_dem_frictionless.csv")

t_fr  = [r["time"] for r in fr]
t_nfr = [r["time"] for r in nfr]

fig, axes = plt.subplots(3, 1, figsize=(10, 10), sharex=True)

# F_max
axes[0].plot(t_fr,  [r["F_max"]    for r in fr],  label="friction μ=0.5", color="steelblue")
axes[0].plot(t_nfr, [r["F_max"]    for r in nfr], label="frictionless",   color="tomato", ls="--")
axes[0].set_ylabel("F_max [N]")
axes[0].set_title("DEM Silo — Maximum Contact Force (PFC2D Exercise 2 equivalent)")
axes[0].legend()

# Highest y
axes[1].plot(t_fr,  [r["highest_y"] for r in fr],  color="steelblue")
axes[1].plot(t_nfr, [r["highest_y"] for r in nfr], color="tomato", ls="--")
axes[1].set_ylabel("Highest particle y [m]")
axes[1].set_title("Highest Particle Position (find_highest equivalent)")

# KE
axes[2].plot(t_fr,  [r["KE"] for r in fr],  color="steelblue", label="friction")
axes[2].plot(t_nfr, [r["KE"] for r in nfr], color="tomato", ls="--", label="frictionless")
axes[2].set_ylabel("KE [J]")
axes[2].set_xlabel("Time [s]")
axes[2].set_title("Kinetic Energy — friction dissipates energy faster")
axes[2].legend()

plt.tight_layout()
plt.savefig(os.path.join(DATA, "python/fig_dem_silo.png"), dpi=150)
print("Saved fig_dem_silo.png")
plt.show()
