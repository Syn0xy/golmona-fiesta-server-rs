const EVENT_ROOM_CREATED = 2;
// const LOBBY_ADDR = "127.0.0.1:25252";
const LOBBY_ADDR = "90.45.108.96:25252";

const lobby_ws = new WebSocket("ws://" + LOBBY_ADDR);

lobby_ws.onopen = (e) => {
    console.log("Lobby connected: " + LOBBY_ADDR);
    lobby_ws.send(
        JSON.stringify({
            room: "create_room",
        }),
    );
};

lobby_ws.onmessage = (e) => {
    const event = JSON.parse(e.data);
    console.log(event);

    if (event.kind == EVENT_ROOM_CREATED) {
        const room_addr = event.data.room_addr;
        const room_ws = new WebSocket("ws://" + room_addr);

        room_ws.onopen = (e) => {
            console.log("Room connected: " + room_addr);
        };

        room_ws.onmessage = (e) => {
            console.log("Room message: " + e.data);
        };
    }
};
