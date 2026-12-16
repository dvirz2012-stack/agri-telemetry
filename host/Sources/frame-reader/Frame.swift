public struct Reading: Equatable {
    public let zoneID: UInt8
    public let uptimeMs: UInt32
    public let tempCentiC: Int16
    public let humidityCentiPct: UInt16
}

let frameLen = 16
let payloadLen: UInt8 = 10
let syncBytes: [UInt8] = [0xAA, 0x55]
let typeReading: UInt8 = 0x01

public enum DecodeError: Error, Equatable {
    case tooShort
    case badSync
    case badLen
    case badCrc
    case unknownMsgType
}

func decodeFrame(frame: [UInt8]) throws(DecodeError) -> (seq: UInt8, reading: Reading) {
    if frame.count < frameLen {
        throw .tooShort
    }
    if frame[0] != syncBytes[0] || frame[1] != syncBytes[1] {
        throw .badSync
    }
    if frame[2] != payloadLen {
        throw .badLen
    }
    
    // `frame[2...13]` covers `len, seq, payload` (bytes 2-13).
    let crc = CRC.crc16CcittFalse(data: Array(frame[2...13]))
    let receivedCrc = UInt16(frame[14]) | (UInt16(frame[15]) << 8)
    if receivedCrc != crc {
        throw .badCrc
    }

    if frame[4] != typeReading {
        throw .unknownMsgType
    }

    let rawTemp = UInt16(frame[10]) | (UInt16(frame[11]) << 8)

    let reading = Reading(
        zoneID: frame[5],
        uptimeMs: UInt32(frame[6])
            | (UInt32(frame[7]) << 8)
            | (UInt32(frame[8]) << 16)
            | (UInt32(frame[9]) << 24),
        tempCentiC: Int16(bitPattern: rawTemp),
        humidityCentiPct: UInt16(frame[12])
            | (UInt16(frame[13]) << 8)
    )

    return (frame[3], reading)
}

