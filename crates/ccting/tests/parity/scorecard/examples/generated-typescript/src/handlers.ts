import { User, CreateUserRequest } from './generated/models';
import { UsersHandlers } from './generated/router';
import { UserStore } from './store';

export function normaliseEmail(email: string): string {
    return email.trim().toLowerCase();
}

export class UserService implements UsersHandlers {
    constructor(private store: UserStore) {}

    async getUser(id: string): Promise<User | undefined> {
        return this.store.find(id);
    }

    async listUsers(): Promise<User[]> {
        return this.store.all();
    }

    async createUser(body: CreateUserRequest): Promise<User> {
        const user: User = {
            id: this.store.nextId(),
            name: body.name.trim(),
            email: normaliseEmail(body.email),
        };
        this.store.put(user);
        return user;
    }

    async deleteUser(id: string): Promise<boolean> {
        return this.store.remove(id);
    }
}
