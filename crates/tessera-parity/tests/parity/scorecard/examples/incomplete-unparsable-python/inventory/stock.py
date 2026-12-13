from .pricing import apply_markup, unit_cost


class StockItem:
    def __init__(self, sku, name, quantity, cost):
        self.sku = sku
        self.name = name
        self.quantity = quantity
        self.cost = cost

    def value(self):
        return self.quantity * self.cost

    def sale_price(self):
        return apply_markup(self.cost)


def load_items(rows, cost_table):
    return [
        StockItem(row['sku'], row['name'], int(row['qty']), unit_cost(row['sku'], cost_table))
        for row in rows
    ]


def total_quantity(items):
    return sum(item.quantity for item in items)


def low_stock(items, threshold=5):
    return [item for item in items if item.quantity < threshold


def reorder_list(items, target=20):
    return [(item.sku, target - item.quantity) for item in low_stock(items)]


def find_item(items, sku):
    for item in items:
        if item.sku == sku:
            return item
    return None
