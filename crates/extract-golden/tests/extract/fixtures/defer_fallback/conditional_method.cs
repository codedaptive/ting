using System;
using System.Collections.Generic;
namespace A.B;
public static class Guards
{
#if X
    public static string Check(string value)
#else
    public static string Check(string value)
#endif
    {
        return value;
    }
}
