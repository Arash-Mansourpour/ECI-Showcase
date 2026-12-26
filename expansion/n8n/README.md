# Run the synthetic reconciliation example

The [workflow JSON](eci-bank-recon-template.json) contains two synthetic rows in the **Classify differences** node. The [sample CSV](sample_recon_synthetic.csv) is a separate dataset. Importing the workflow does not load that file.

1. Download the raw workflow JSON. Check that the saved file starts with a JSON object rather than an HTML page.
2. In n8n, create a blank workflow and import the downloaded file using [Import from File](https://docs.n8n.io/workflows/export-import/) in the workflow menu.
3. Keep the workflow inactive. Inspect the three connected nodes in order, **Manual trigger → Classify differences → Summary**. The example needs no credentials or external account. Use synthetic values only.
4. Run the workflow manually and open the output of **Summary**. Inspect the first item's JSON.

| Field | Expected value |
| --- | --- |
| `total` | 2 |
| `unmatched` | 1 |
| `items[0].date` | `1404-09-02` |
| `items[0].diff` | 75000 |

The first row balances. The second uses 2,000,000 minus 1,925,000. Only unmatched rows reach the summary's `items` array.

To check the match case, set the second synthetic row's `book` value to `2000000` in **Classify differences** and run again. Expect two total rows, zero unmatched and an empty array. Restore `1925000` to reproduce the original result.

If the output differs, check that both code nodes run once for all items and that no pinned output is replacing the current run. This exercise demonstrates the bundled example only. It provides no customer or revenue evidence.
