from typing import Tuple

__version__: str

def compile(qasm_str: str, eps: float = 1e-3) -> Tuple[str, str]:
    """Compile an OpenQASM 2.0 or 3.0 circuit string into Clifford+T OpenQASM 3.0 and a JSON resource report."""
    ...

def verify(reference_qasm: str, compiled_qasm: str, eps: float = 1e-3) -> bool:
    """Verify equivalence of two OpenQASM circuits up to global phase within tolerance `eps`."""
    ...
