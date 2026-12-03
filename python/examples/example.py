"""Print the same results and error details as the C library example."""

import sys

import ricemath_energy_basic as energy


def main() -> None:
    """Call both precisions, fit points, step a network, and show two input errors."""
    sys.stdout.write(f"hdd_met_office {energy.hdd_met_office(5, 20, 15.5):.17g}\n")
    sys.stdout.write(f"hdd_single_sine {energy.hdd_single_sine(5, 20, 15.5):.17g}\n")
    days = [(5, 15), (8, 22), (12, 30)]
    total = energy.degree_day_sum(
        days, 15.5, energy.DegreeDayKind.HEATING, energy.DailyMethod.SINGLE_SINE
    )
    sys.stdout.write(f"degree_day_sum {total:.17g}\n")
    sys.stdout.write(f"balance_point {energy.balance_point(20, 500, 250):.17g}\n")
    sys.stdout.write(
        f"enhanced_flow {energy.enhanced_flow(0.1, 0.65, -20, 4, 0.05, 0.1, 0.6):.17g}\n"
    )
    fit = energy.power_law_fit([10, 20, 30, 50], [0.4, 0.62, 0.8, 1.1])
    sys.stdout.write(f"power_law_fit {fit.c:.17g} {fit.n:.17g} {fit.r_squared:.17g}\n")
    sys.stdout.write(f"rc1_step {energy.rc1_step(0.01, 2e6, 3600, 20, 5, 1500):.17g}\n")
    net = energy.TwoNode(1e6, 2e7, 100, 500, 20)
    sys.stdout.write(
        "two_node_step {:.17g} {:.17g}\n".format(
            *energy.two_node_step(net, 3600, (20, 19), 5, 1000, 200)
        )
    )
    sys.stdout.write(f"hdd_single_sine_f32 {energy.hdd_single_sine_f32(5, 20, 15.5):.9g}\n")
    try:
        energy.hdd_mean(10, 5, 18)
    except energy.EnergyBasicError as error:
        write_error(error)
    try:
        energy.two_node_steady(energy.TwoNode(0, 2e7, 100, 500, 20), 5, 1000, 200)
    except energy.EnergyBasicError as error:
        write_error(error)


def write_error(error: energy.EnergyBasicError) -> None:
    """Use the C example's names for the status kind and original core input field."""
    sys.stdout.write(
        f"error code={error.code} kind={error.status} name={error.status_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n"
    )


if __name__ == "__main__":
    main()
