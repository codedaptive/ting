MARKUP = 1.35


def unit_cost(sku, cost_table):
    return float(cost_table.get(sku, 0))


def apply_markup(cost, markup=MARKUP):
    return round(cost * markup, 2)


def inventory_value(items):
    return round(sum(item.value() for item in items), 2)
