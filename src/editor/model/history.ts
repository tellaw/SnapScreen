/** Annulation par instantanés : le document ne contient que de petits objets. */
export class History<T> {
  private past: T[] = [];
  private future: T[] = [];
  present: T;
  private readonly limit: number;

  constructor(initial: T, limit = 200) {
    this.limit = limit;
    this.present = initial;
  }

  get canUndo() {
    return this.past.length > 0;
  }
  get canRedo() {
    return this.future.length > 0;
  }

  commit(next: T) {
    if (JSON.stringify(next) === JSON.stringify(this.present)) return;
    this.past.push(this.present);
    if (this.past.length > this.limit) this.past.shift();
    this.present = next;
    this.future = [];
  }

  undo() {
    const previous = this.past.pop();
    if (previous === undefined) return;
    this.future.push(this.present);
    this.present = previous;
  }

  redo() {
    const next = this.future.pop();
    if (next === undefined) return;
    this.past.push(this.present);
    this.present = next;
  }
}
