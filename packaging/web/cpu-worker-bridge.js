let acknowledge;

export function cpu_progress(message, pcm) {
    if (!pcm) {
        self.postMessage({ done: false, packet: [message] });
        return;
    }
    return new Promise(resolve => {
        acknowledge = resolve;
        self.postMessage({ done: false, packet: [message, pcm] }, [pcm.buffer]);
    });
}

export function acknowledgeProgress() {
    const resolve = acknowledge;
    acknowledge = undefined;
    resolve?.();
}
