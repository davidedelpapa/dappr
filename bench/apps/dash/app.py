"""The benchmark's app, in Dash: the same page as the other frameworks'
(see bench/README.md).

It reads data/crates-ROWS.csv, ROWS from the BENCH_ROWS environment variable
(10000 if unset), once, when the server starts.
"""

import os

import pandas as pd
import plotly.express as px
from dash import Dash, Input, Output, dash_table, dcc, html

crates = pd.read_csv(f"data/crates-{os.environ.get('BENCH_ROWS', '10000')}.csv")

app = Dash(__name__)
app.layout = html.Main([
    html.H1("Crates"),
    html.Label(["Filter by name", dcc.Input(id="query", value="", debounce=True)]),
    dcc.Graph(id="chart"),
    dash_table.DataTable(id="table", page_size=1000),
    html.P(id="count"),
])


@app.callback(
    Output("chart", "figure"),
    Output("table", "data"),
    Output("count", "children"),
    Input("query", "value"),
)
def update(query):
    query = (query or "").lower()
    matching = crates[crates["crate"].str.lower().str.contains(query, regex=False)]
    matching = matching.sort_values("downloads", ascending=False)
    per_category = matching.groupby("category", as_index=False)["downloads"].sum()
    chart = px.bar(per_category, x="category", y="downloads")
    count = f"Showing {len(matching)} of {len(crates)} crates"
    return chart, matching.head(1000).to_dict("records"), count


if __name__ == "__main__":
    app.run(port=int(os.environ.get("PORT", "8050")))
