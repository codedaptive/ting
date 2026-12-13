from .pricing import inventory_value
from .stock import low_stock, reorder_list, total_quantity


def format_line(item):
    return f"{item.sku:<10} {item.name:<20} {item.quantity:>5} {item.sale_price():>8.2f}"


def summary(items):
    lines = [format_line(item) for item in items]
    lines.append(f"units: {total_quantity(items)}  value: {inventory_value(items):.2f}")
    return "\n".join(lines)


def reorder_report(items):
    shortages = low_stock(items)
    lines = [f"{sku}: order {amount}" for sku, amount in reorder_list(items)]
    return f"{len(shortages)} items low\n" + "\n".join(lines)
