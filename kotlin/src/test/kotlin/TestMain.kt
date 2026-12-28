import com.ricemath.energybasic.kotlin.EnergyBasicException
import com.ricemath.energybasic.kotlin.ErrorKind
import com.ricemath.energybasic.kotlin.Measured
import com.ricemath.energybasic.kotlin.balancePoint
import com.ricemath.energybasic.kotlin.errorKind
import com.ricemath.energybasic.kotlin.errorKindName
import com.ricemath.energybasic.kotlin.hddMean
import com.ricemath.energybasic.kotlin.measured
import com.ricemath.energybasic.kotlin.powerLawFit
import com.ricemath.energybasic.kotlin.version
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

private val WRAPPER: Class<*> = Class.forName("com.ricemath.energybasic.kotlin.EnergyBasicKt")
private val CALLS: List<Method> = WRAPPER.declaredMethods.filter { !it.isSynthetic }
private val HEADERS = listOf(
    "capi/include/ricemath_energybasic.h",
    "capi/include/ricemath_energybasic_uncertain.h",
)

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(text: String): String {
    val out = StringBuilder()
    var upper = false
    for (c in text) {
        if (c == '_') upper = true else { out.append(if (upper) c.uppercaseChar() else c); upper = false }
    }
    return out.toString()
}

private fun kindOf(method: Method): String {
    val types = method.parameterTypes
    if (types.any { it == Measured::class.java }) return "u"
    val single = types.any { it == Float::class.javaPrimitiveType || it == FloatArray::class.java ||
        it.simpleName.endsWith("F32") }
    return if (single) "f32" else "f64"
}

private fun cToKotlin(name: String): Pair<String, String> {
    val rules = listOf(
        Triple("_propagate_f32", "_propagate", "f32"), Triple("_propagate", "_propagate", "f64"),
        Triple("_f32_u", "", "uf32"), Triple("_u", "", "u"), Triple("_f32", "", "f32"),
    )
    for ((suffix, tail, kind) in rules) {
        if (name.endsWith(suffix)) return Pair(camel(name.dropLast(suffix.length) + tail), kind)
    }
    return Pair(camel(name), "f64")
}

private fun headerNames(): List<String> {
    val names = sortedSetOf<String>()
    for (header in HEADERS) {
        for (m in Regex("rm_energybasic_(\\w+)\\(").findAll(Files.readString(Path.of(header)))) {
            names.add(m.groupValues[1])
        }
    }
    return names.toList()
}

private fun notInPackage(): Map<String, String> {
    val map = linkedMapOf<String, String>()
    for (line in Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))) {
        if (line.isBlank()) continue
        val parts = line.split("\t")
        check(parts.size == 2 && parts[1].isNotBlank(), "tsv line needs a function and a reason: $line")
        map[parts[0]] = parts[1]
    }
    return map
}

private fun coverage() {
    val names = headerNames()
    check(names.isNotEmpty(), "no function name found in the C headers")
    val have = CALLS.map { Pair(it.name, kindOf(it)) }.toSet()
    val listed = notInPackage()
    val missing = names.filter { cToKotlin(it) !in have && it !in listed }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv: " + missing.joinToString())
    val stale = listed.keys.filter { it !in names || cToKotlin(it) in have }
    check(stale.isEmpty(), "line of not-in-this-package.tsv is wrong: " + stale.joinToString())
    println("coverage: ${names.size - listed.size} C functions have a call, ${listed.size} are listed as not in this package")
}

private fun errors() {
    try {
        hddMean(Double.NaN, 20.0, 18.0)
        throw AssertionError("accepted NaN")
    } catch (error: EnergyBasicException) {
        check(error.kind() == ErrorKind.INVALID_INPUT, "kind")
        check(error.field() == "t_min", "field")
        check(error.reason().isNotEmpty() && error.message!!.contains("INVALID_INPUT"), "message")
        check(error.position() == 0, "position")
    }
    check(balancePoint(20.0, 500.0, 250.0) == 18.0, "recovery")
    check(balancePoint(20f, 500f, 250f) == 18f, "float example")
    check(balancePoint(tSet = 20.0, gains = 500.0, ua = 250.0) == 18.0, "named arguments")
    val result = balancePoint(measured(20.0), measured(500.0), measured(250.0, stdDev = 0.5))
    check(result.value() == 18.0 && result.stdDev() > 0.0, "measured result")
    check(version().isNotBlank(), "version")
    check(errorKind(0) == ErrorKind.OK, "success kind")
    check(errorKindName(257) == "invalid_input", "kind name")
    try {
        powerLawFit(doubleArrayOf(1.0, 2.0), doubleArrayOf(1.0))
        throw AssertionError("accepted mismatched slices")
    } catch (error: EnergyBasicException) {
        check(error.kind() == ErrorKind.INVALID_INPUT, "mismatch kind")
    }
    println("errors: passed")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"), "page still says in preparation")
    val names = CALLS.map { it.name }.filter { it != "measured" }.toSortedSet()
    val absent = names.filter { !text.contains("`$it(") }
    check(absent.isEmpty(), "functions that the page does not show: " + absent.joinToString())
    for (part in listOf("## Complete example", "## Read an error", "## Release notes", "```kotlin")) {
        check(text.contains(part), "page has no $part")
    }
    println("page: ${names.size} function names found on the page")
}

private fun scalars(v: DoubleArray): MutableList<Any> = v.map { it as Any }.toMutableList()

private fun shaped(values: DoubleArray, lead: Int, widths: IntArray, vararg order: Int): MutableList<Any> {
    val args = scalars(values.copyOf(lead))
    var at = lead
    for (width in widths) {
        val size = values[at++].toInt() * width
        args.add(values.copyOfRange(at, at + size))
        at += size
    }
    check(at == values.size, "stream shape")
    return order.map { args[it - 1] }.toMutableList()
}

private fun networkArgs(name: String, v: DoubleArray): MutableList<Any> {
    val n = v[0].toInt()
    var at = 1
    val args = mutableListOf<Any>()
    for (width in intArrayOf(n, n, n * n)) {
        args.add(v.copyOfRange(at, at + width))
        at += width
    }
    if (name.contains("step")) {
        args.add(v[at++])
        args.add(v.copyOfRange(at, at + n))
        at += n
    }
    if (!name.endsWith("time_constants")) {
        args.add(v[at++])
        args.add(v.copyOfRange(at, at + n))
        at += n
    }
    check(at == v.size, "network shape")
    args.add(DoubleArray(n))
    return args
}

private fun twoNodeArgs(name: String, v: DoubleArray, first: MutableList<Any>): MutableList<Any> {
    val args = first
    args.subList(0, 5).clear()
    args.add(0, v.copyOf(5))
    if (name == "two_node_step" || name == "two_node_simulate") {
        args.removeAt(2)
        args.removeAt(2)
        args.add(2, v.copyOfRange(6, 8))
    }
    if (name != "two_node_simulate") args.add(DoubleArray(2))
    return args
}

private fun baseArgs(name: String, v: DoubleArray): MutableList<Any> = when (name) {
    "degree_days_hitchin_months" -> shaped(v, 3, intArrayOf(2), 4, 1, 2, 3)
    "ach_from_decay_series" -> shaped(v, 1, intArrayOf(1, 1), 2, 3, 1)
    "degree_day_regression" -> shaped(v, 2, intArrayOf(1, 1), 3, 4, 1, 2)
    "variable_base_fit" -> shaped(v, 4, intArrayOf(1, 1), 5, 6, 1, 2, 3, 4)
    "neutral_level" -> shaped(v, 4, intArrayOf(3), 5, 1, 2, 3, 4)
    "stack_flows" -> shaped(v, 4, intArrayOf(3, 1), 5, 1, 2, 3, 4, 6)
    "rc1_simulate", "rc1_heat_for_setpoints" -> shaped(v, 4, intArrayOf(1, 1, 1), 1, 2, 3, 4, 5, 6, 7)
    "two_node_simulate" ->
        shaped(v, 8, intArrayOf(1, 1, 1, 2), 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
    "temperature_bins" -> shaped(v, 2, intArrayOf(1, 1), 3, 1, 2, 4)
    "degree_days_from_bins" -> shaped(v, 2, intArrayOf(1, 1), 3, 4, 1, 2)
    "bin_energy" -> shaped(v, 3, intArrayOf(1, 1), 4, 5, 1, 2, 3)
    else -> scalars(v)
}

private fun decode(name: String, v: DoubleArray): MutableList<Any> {
    val args = baseArgs(name, v)
    return when {
        name.startsWith("two_node_") -> twoNodeArgs(name, v, args)
        name == "power_law_fit" -> {
            val dp = v[0].toInt()
            val q = v[1].toInt()
            check(v.size == 2 + dp + q, "fit shape")
            mutableListOf(v.copyOfRange(2, 2 + dp), v.copyOfRange(2 + dp, v.size))
        }
        name == "hdd_hourly" || name == "cdd_hourly" ->
            mutableListOf(v.copyOfRange(1, v.size), v[0])
        name == "degree_day_sum" -> mutableListOf(v.copyOfRange(3, v.size), v[0], v[1], v[2])
        name.startsWith("iso13790_5r1c_") -> {
            val list = mutableListOf<Any>(v.copyOf(6), v[6], v[7], v.copyOfRange(8, 13))
            if (name.endsWith("demand_cn")) list.add(v[13])
            list
        }
        name == "iso13790_gain_split" -> args.apply { add(DoubleArray(3)) }
        name.startsWith("rc_network_") -> networkArgs(name, v)
        else -> args
    }
}

private fun convert(value: Any, type: Class<*>): Any {
    if (type == Double::class.javaPrimitiveType) return (value as Number).toDouble()
    if (type == Float::class.javaPrimitiveType) return (value as Number).toFloat()
    if (type == Int::class.javaPrimitiveType) return (value as Number).toInt()
    if (type == Long::class.javaPrimitiveType) return (value as Number).toLong()
    if (type == DoubleArray::class.java) return value
    val values = value as DoubleArray
    if (type == FloatArray::class.java) return FloatArray(values.size) { values[it].toFloat() }
    val components = type.recordComponents
    val types = Array<Class<*>>(components.size) { components[it].type }
    val args = Array<Any>(components.size) { convert(values[it], types[it]) }
    return type.getDeclaredConstructor(*types).newInstance(*args)
}

private fun flatten(value: Any?, out: MutableList<Double>) {
    when (value) {
        null -> return
        is Number -> out.add(value.toDouble())
        is DoubleArray -> value.forEach { out.add(it) }
        is FloatArray -> value.forEach { out.add(it.toDouble()) }
        else -> for (c in value.javaClass.recordComponents) flatten(c.accessor.invoke(value), out)
    }
}

private fun bits(values: List<Double>): String =
    values.joinToString(",") { String.format("%016x", it.toRawBits()) }

private fun select(name: String, single: Boolean): Method? {
    var selected: Method? = null
    for (method in CALLS) {
        if (method.name == name && kindOf(method) == (if (single) "f32" else "f64")) selected = method
    }
    return selected
}

private fun replay(line: String): String? {
    val row = line.split("\t")
    check(row.size == 8 && row[0] == "R", "row format")
    val name = camel(row[2])
    val selected = select(name, row[1] == "f32")
    check(selected != null, "missing replay method $name")
    check(selected!!.parameters.all { it.isNamePresent }, "compile with -java-parameters")
    val values = if (row[4].isEmpty()) DoubleArray(0) else
        row[4].split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()
    val decoded = decode(row[2], values)
    val types = selected.parameterTypes
    check(types.size == decoded.size, "$name argument count ${decoded.size} expected ${types.size}")
    val args = Array<Any>(types.size) { convert(decoded[it], types[it]) }
    var code = "0"
    var resultBits = "-"
    var field = "-"
    try {
        val result = selected.invoke(null, *args)
        val flat = mutableListOf<Double>()
        flatten(result, flat)
        for (i in args.indices) if (selected.parameters[i].name == "out") flatten(args[i], flat)
        resultBits = bits(flat)
    } catch (wrapped: InvocationTargetException) {
        val error = wrapped.cause as? EnergyBasicException ?: throw wrapped
        code = error.code().toString()
        field = error.field().ifEmpty { "-" }
    }
    if (code != row[5] || resultBits != row[6] || field != row[7]) {
        return "${row[1]} ${row[2]} ${row[3]}: expected ${row[5]}/${row[6]}/${row[7]}; got $code/$resultBits/$field"
    }
    return null
}

private fun alteredRowsDiffer(lines: List<String>) {
    for (precision in listOf("f64", "f32")) {
        for (column in intArrayOf(5, 6, 7)) {
            val row = lines.filter { it.startsWith("R\t$precision\t") }.map { it.split("\t").toMutableList() }
                .first { (it[5] == "0") == (column == 6) }
            row[column] = if (column == 5) (row[column].toInt() + 256).toString() else row[column] + "0"
            check(replay(row.joinToString("\t")) != null, "replay must reject altered expectations")
        }
    }
}

private fun replayAll(path: String) {
    val lines = Files.readAllLines(Path.of(path))
    val seen = mutableSetOf<Pair<String, String>>()
    var rows = 0
    for (line in lines) {
        if (!line.startsWith("R\t")) continue
        val difference = replay(line)
        check(difference == null, difference ?: "")
        val fields = line.split("\t")
        seen.add(Pair(camel(fields[2]), fields[1]))
        rows++
    }
    check(rows > 0 && lines.last() == "END $rows", "END row count")
    alteredRowsDiffer(lines)
    for (method in CALLS.sortedBy { it.name }) {
        val kind = kindOf(method)
        if (kind != "u" && Pair(method.name, kind) !in seen && method.name != "measured") {
            val reason = if (method.name.endsWith("Propagate")) "the reference stream has no rows for the uncertain calls"
                else "the reference stream has no row for it"
            println("no replay data: ${method.name} ($kind): $reason")
        }
    }
    println("replay: $rows rows, ${seen.size} calls, equal bits; altered rows are refused")
}

fun main(args: Array<String>) {
    when (args.getOrNull(0)) {
        "coverage" -> coverage()
        "replay" -> replayAll(args[1])
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
