"""The benchmark's app, in Streamlit: the same page as the other frameworks'
(see bench/README.md). stlite runs this same file in the browser.

It reads data/crates-ROWS.csv, ROWS from the page's ?rows= (10000 if absent),
cached as the Streamlit documentation recommends.
"""

import pandas as pd
import streamlit as st


@st.cache_data
def load(rows: str) -> pd.DataFrame:
    return pd.read_csv(f"data/crates-{rows}.csv")


crates = load(st.query_params.get("rows", "10000"))

st.title("Crates")
query = st.text_input("Filter by name")

matching = crates[crates["crate"].str.lower().str.contains(query.lower(), regex=False)]
matching = matching.sort_values("downloads", ascending=False)
per_category = matching.groupby("category", as_index=False)["downloads"].sum()

st.bar_chart(per_category, x="category", y="downloads")
st.dataframe(matching.head(1000), hide_index=True)
st.write(f"Showing {len(matching)} of {len(crates)} crates")
