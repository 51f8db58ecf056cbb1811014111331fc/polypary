export declare const db: {
  payments: { create(orderId: string, amount: number): Promise<string> };
  stock: { count(sku: string): Promise<number> };
};
export declare const mailer: { send(receipt: string, body: string): Promise<void> };
