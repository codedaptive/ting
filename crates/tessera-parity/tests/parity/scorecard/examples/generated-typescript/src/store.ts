import { User } from './generated/models';

export class UserStore {
    private users = new Map<string, User>();
    private counter = 0;

    nextId(): string {
        this.counter += 1;
        return `u${this.counter}`;
    }

    find(id: string): User | undefined {
        return this.users.get(id);
    }

    all(): User[] {
        return Array.from(this.users.values());
    }

    put(user: User): void {
        this.users.set(user.id, user);
    }

    remove(id: string): boolean {
        return this.users.delete(id);
    }
}
