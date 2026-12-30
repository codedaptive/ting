import { DefaultApi } from './generated/api';
import { UsersRouter } from './generated/router';
import { UserService } from './handlers';
import { UserStore } from './store';

export function createServer(): UsersRouter {
    const router = new UsersRouter();
    router.register(new UserService(new UserStore()));
    return router;
}

export async function syncFromRemote(api: DefaultApi, router: UsersRouter): Promise<number> {
    const users = await api.listUsers();
    for (const user of users) {
        await router.dispatch('POST', '/users', { name: user.name, email: user.email });
    }
    return users.length;
}

export async function main(basePath: string): Promise<void> {
    const api = new DefaultApi({ basePath, fetchApi: fetch });
    const router = createServer();
    const count = await syncFromRemote(api, router);
    const listed = await router.dispatch('GET', '/users');
    console.log(`synced ${count}, serving ${listed.body.length}`);
}
