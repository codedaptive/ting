import grpc

import orders_pb2
import orders_pb2_grpc
from pricing import line_total


def place_order(stub, customer_id, sku, quantity):
    request = orders_pb2.OrderRequest(customer_id=customer_id, sku=sku, quantity=quantity)
    return stub.PlaceOrder(request)


def fetch_order(stub, order_id):
    return stub.GetOrder(orders_pb2.OrderLookup(order_id=order_id))


def quote_and_place(stub, customer_id, sku, quantity):
    expected = line_total(sku, quantity)
    reply = place_order(stub, customer_id, sku, quantity)
    return reply, round(expected - reply.total, 2)


def run(target='localhost:50051'):
    with grpc.insecure_channel(target) as channel:
        stub = orders_pb2_grpc.OrderServiceStub(channel)
        reply, saving = quote_and_place(stub, 'cust-042', 'gadget', 3)
        confirmed = fetch_order(stub, reply.order_id)
        print(confirmed.order_id, confirmed.status, confirmed.total, saving)


if __name__ == '__main__':
    run()
