"""The benchmark's app, in Shiny for Python: the same page as the other
frameworks' (see bench/README.md).

It reads data/crates-ROWS.csv, ROWS from the BENCH_ROWS environment variable
(10000 if unset), once, when the server starts.
"""

import os

import matplotlib.pyplot as plt
import pandas as pd
from shiny import App, reactive, render, ui

crates = pd.read_csv(f"data/crates-{os.environ.get('BENCH_ROWS', '10000')}.csv")

app_ui = ui.page_fixed(
    ui.h1("Crates"),
    ui.input_text("query", "Filter by name", update_on="blur"),
    ui.output_plot("chart"),
    ui.output_data_frame("table"),
    ui.output_text("count"),
)


def server(input, output, session):
    @reactive.calc
    def matching():
        query = input.query().lower()
        found = crates[crates["crate"].str.lower().str.contains(query, regex=False)]
        return found.sort_values("downloads", ascending=False)

    @render.plot
    def chart():
        per_category = matching().groupby("category", as_index=False)["downloads"].sum()
        fig, ax = plt.subplots()
        ax.bar(per_category["category"], per_category["downloads"])
        ax.tick_params(axis="x", labelrotation=45)
        return fig

    @render.data_frame
    def table():
        return matching().head(1000)

    @render.text
    def count():
        return f"Showing {len(matching())} of {len(crates)} crates"


app = App(app_ui, server)
