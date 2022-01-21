import type { RequestHandler } from '@sveltejs/kit'
import replayReader from 'replay-reader';

export const post: RequestHandler = async ({ request }) => {
    const file = (await request.formData()).get("replay_file") as File

    const reader = new replayReader.ReplayReader(
        Buffer.from(await file.arrayBuffer()),
        { debug: undefined, resolveAccountNames: true }
    )
    const replay = await reader.parse()

    return {
        status: 200,
        headers: {
            "Content-Type": "application/json",
        },
        body: JSON.stringify({
            replay
        })
    }
}