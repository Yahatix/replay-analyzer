import { queryAccounts, UserInfo } from '$lib/Http'
import type { RequestHandler } from "@sveltejs/kit"

type ParamsType = string[]
type ResponseType = {
    accounts: UserInfo[]
}

export const post: RequestHandler<ParamsType, ResponseType> = async ({ request }) => {
    const data = await request.json()

    const accounts = (await queryAccounts(data)).flat(1)

    return {
        status: 200,
        body: {
            accounts
        }
    }
}