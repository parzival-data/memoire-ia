// Amounts in euros.
export function deliveryFee(basket) {
  if (basket.total >= 45) return 0;
  return 4.9;
}
