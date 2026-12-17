package okio

expect open class ByteString
// Trusted internal constructor doesn't clone data.
internal constructor(data: ByteArray) : Comparable<ByteString> {
  fun hex(): String
  fun toByteArray(): ByteArray
}

private fun messageToResponse(message: DomainMessage) = when (message) {
    CustomerRequired,
    EmailInvalid,
        -> "There is an error in your request"
}
