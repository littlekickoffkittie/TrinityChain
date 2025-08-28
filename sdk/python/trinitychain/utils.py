import hashlib
import json

def generate_transaction_hash(transaction_data: dict) -> str:
    """
    Generates a SHA-256 hash for a given transaction dictionary.
    """
    # Convert the dictionary to a JSON string, ensuring keys are sorted for consistency.
    encoded_string = json.dumps(transaction_data, sort_keys=True).encode()
    return hashlib.sha256(encoded_string).hexdigest()

def format_currency(amount: float, currency_symbol: str = "TRIN") -> str:
    """
    Formats a numeric amount into a currency string.
    """
    return f"{amount:.8f} {currency_symbol}"
