PRICES = {'widget': 2.5, 'gadget': 12.0, 'gizmo': 7.25}
LOYAL_CUSTOMERS = {'cust-001', 'cust-042'}


def unit_price(sku):
    return PRICES.get(sku, 0.0)


def line_total(sku, quantity):
    return round(unit_price(sku) * quantity, 2)


def apply_discount(total, customer_id):
    if customer_id in LOYAL_CUSTOMERS:
        return round(total * 0.9, 2)
    return total
