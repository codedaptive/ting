package com.example.app

import io.ktor.http.HttpStatusCode
import io.ktor.server.application.Application

fun main() {
    embeddedServer(
        factory = Netty,
        port = 8080,
        module = Application::exampleModule,
    ).start(wait = true)
}

fun Application.exampleModule() {
    configureRouting()
}

private fun customerToResponse(customer: CustomerDto) = HttpStatusCode.OK to customer

private fun messageToResponse(message: DomainMessage) = when (message) {
    CustomerRequired,
    EmailInvalid,
        -> HttpStatusCode.BadRequest to "There is an error in your request"

// exposed errors
    CustomerNotFound,
        -> HttpStatusCode.NotFound to "Unknown customer"
}
