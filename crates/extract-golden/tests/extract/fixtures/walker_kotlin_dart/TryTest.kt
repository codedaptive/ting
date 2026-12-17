package com.example.result

import kotlin.test.Test
import kotlin.test.assertEquals

class TryTest {
    private sealed interface TryError {
        data object TryError1 : TryError
        data object TryError2 : TryError
    }

    class TryFind {
        private val limit = 3

        @Test
        fun returnsMatchingElement() {
            val result = listOf(1, 2, 3, 4).tryFind { element ->
                Ok(element == limit)
            }

            assertEquals(
                expected = Ok(3),
                actual = result,
            )
        }
    }

    class TryFold {

        @Test
        fun returnsFirstErrorIfErr() {
            val result: Result<Int, TryError> = listOf(5, 10, 15, 20, 25).tryFold(
                initial = 1,
                operation = { a, b ->
                    when (b) {
                        (5 + 10) -> Err(TryError.TryError1)
                        (5 + 10 + 15 + 20) -> Err(TryError.TryError2)
                        else -> Ok(a * b)
                    }
                },
            )

            assertEquals(
                expected = Err(TryError.TryError1),
                actual = result,
            )
        }
    }
}
