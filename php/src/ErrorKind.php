<?php
declare(strict_types=1);

namespace RiceMath\EnergyBasic;

/** The kind of an error. The values 1 to 5 are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    /** No C library file could be loaded. */
    case LibraryNotFound = 100;
    /** A PHP argument cannot be given to the C library. */
    case BadArgument = 101;
}
