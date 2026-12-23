# SPDX-License-Identifier: GPL-3.0-only
"""Concrete types for generated standard API probes."""
import re


PARAMETER = re.compile(r"\b[A-Z]\b")
CSV_ROW = "csv struct SampleRow(int count);"


def specialize(module, ty, *, alias=None):
    """Supply real implementations of traits and values for const arguments."""
    arguments = {}
    if module == "streams":
        owner = alias or module
        arguments = {"R": f"{owner}.Memory", "W": f"{owner}.Sink"}
    elif module == "csv":
        # The typed CSV functions require a record, including T:csv+send.
        arguments = {"T": "SampleRow"}
    elif module == "core" and "array<" in ty:
        arguments = {"N": "4"}
    return PARAMETER.sub(lambda match: arguments.get(match[0], "int"), ty)
