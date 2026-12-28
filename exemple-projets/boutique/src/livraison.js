// Montants en euros.
export function fraisDeLivraison(panier) {
  if (panier.total >= 45) return 0;
  return 4.9;
}
