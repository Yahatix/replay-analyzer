import fs from "fs"
import replayReader from 'replay-reader';


import type { RequestHandler } from "@sveltejs/kit"

const replayDir = "/mnt/c/Users/tim/AppData/Local/FortniteGame/Saved/Demos"

export const get: RequestHandler = async () => {
    const replayFiles = await fs.readdirSync(replayDir, { withFileTypes: true })
        .filter(f => !f.isDirectory())
        .map(f => f.name);


    return {
        status: 200,
        body: {
            replayFiles
        }
    }
}

export const post: RequestHandler = async ({ request }) => {
    const data = await request.json()

    const reader = new replayReader.ReplayReader(
        `${replayDir}/${data.fileName}`,
        { debug: undefined, resolveAccountNames: true }
    )
    const replay = await reader.parse()

    return {
        status: 200,
        body: JSON.stringify({
            replay
        })
    }
}