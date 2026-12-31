from concurrent import futures

import grpc

import orders_pb2
import orders_pb2_grpc
from pricing import apply_discount, line_total


class OrderServicer(orders_pb2_grpc.OrderServiceServicer):

    def __init__(self):
        self._orders = {}
        self._next_id = 1

    def PlaceOrder(self, request, context):
        if request.quantity <= 0:
            context.abort(grpc.StatusCode.INVALID_ARGUMENT, 'quantity must be positive')
        order_id = self._allocate_id()
        total = apply_discount(line_total(request.sku, request.quantity), request.customer_id)
        reply = orders_pb2.OrderReply(order_id=order_id, status='PLACED', total=total)
        self._orders[order_id] = reply
        return reply

    def GetOrder(self, request, context):
        reply = self._orders.get(request.order_id)
        if reply is None:
            context.abort(grpc.StatusCode.NOT_FOUND, 'no such order')
        return reply

    def _allocate_id(self):
        order_id = 'ord-%06d' % self._next_id
        self._next_id += 1
        return order_id


def serve(port=50051):
    server = grpc.server(futures.ThreadPoolExecutor(max_workers=4))
    orders_pb2_grpc.add_OrderServiceServicer_to_server(OrderServicer(), server)
    server.add_insecure_port('[::]:%d' % port)
    server.start()
    server.wait_for_termination()


if __name__ == '__main__':
    serve()
