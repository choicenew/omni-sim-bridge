// OmniSIM Bridge Source-Available Noncommercial License — Copyright (c) 2026 choicenew. All rights reserved.

import Foundation

/// Request payload sent to `POST /v1/push/register` on `relay-worker`.
public struct PushRegistrationRequest: Codable, Equatable {
    public let deviceId: String
    public let platform: String
    public let voipToken: String
    public let sandbox: Bool

    public init(deviceId: String, platform: String = "ios", voipToken: String, sandbox: Bool = false) {
        self.deviceId = deviceId
        self.platform = platform
        self.voipToken = voipToken
        self.sandbox = sandbox
    }
}

/// Response payload returned by `POST /v1/push/register` on `relay-worker`.
public struct PushRegistrationResponse: Codable, Equatable {
    public let ok: Bool
    public let deviceId: String
    public let platform: String
}

/// VoIP wake payload delivered via APNs/PushKit matching the relay-worker envelope format.
public struct PushWakePayload: Codable, Equatable {
    public let v: Int
    public let id: String
    public let type: String
    public let transport: TransportKind
    public let callId: String
    public let generation: Int
    public let simSlot: Int
    public let from: String?
    public let displayName: String?

    public init(
        v: Int = 1,
        id: String,
        type: String = "call.incoming",
        transport: TransportKind = .relay,
        callId: String,
        generation: Int = 0,
        simSlot: Int = 0,
        from: String? = nil,
        displayName: String? = nil
    ) {
        self.v = v
        self.id = id
        self.type = type
        self.transport = transport
        self.callId = callId
        self.generation = generation
        self.simSlot = simSlot
        self.from = from
        self.displayName = displayName
    }

    /// Converts the wake payload into a unified OmniSIM `Envelope`.
    public func toEnvelope(ts: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) -> Envelope {
        var payload: [String: String] = [:]
        if let from = from { payload["from"] = from }
        if let displayName = displayName { payload["displayName"] = displayName }
        return Envelope(
            v: v,
            id: id,
            type: type,
            ts: ts,
            transport: transport,
            callId: callId,
            generation: generation,
            simSlot: simSlot,
            payload: payload
        )
    }

    /// Parses a PushKit `dictionaryPayload` into a strongly typed `PushWakePayload`.
    public static func decode(from dictionary: [AnyHashable: Any]) throws -> PushWakePayload {
        let data = try JSONSerialization.data(withJSONObject: dictionary, options: [])
        return try JSONDecoder().decode(PushWakePayload.self, from: data)
    }
}

/// Client helper for registering PushKit VoIP tokens with the OmniSIM Cloudflare relay worker.
public final class PushKitRelayClient {
    public let baseURL: URL
    private let session: URLSession

    public init(baseURL: URL, session: URLSession = .shared) {
        self.baseURL = baseURL
        self.session = session
    }

    /// Formats a raw APNs VoIP token `Data` buffer as a lowercase hex string.
    public static func hexToken(from tokenData: Data) -> String {
        tokenData.map { String(format: "%02x", $0) }.joined()
    }

    /// Registers a VoIP push token against `POST /v1/push/register`.
    public func register(
        request: PushRegistrationRequest,
        completion: @escaping (Result<PushRegistrationResponse, Error>) -> Void
    ) {
        let endpoint = baseURL.appendingPathComponent("v1/push/register")
        var urlRequest = URLRequest(url: endpoint)
        urlRequest.httpMethod = "POST"
        urlRequest.setValue("application/json", forHTTPHeaderField: "Content-Type")

        do {
            urlRequest.httpBody = try JSONEncoder().encode(request)
        } catch {
            completion(.failure(error))
            return
        }

        let task = session.dataTask(with: urlRequest) { data, response, error in
            if let error = error {
                completion(.failure(error))
                return
            }
            guard let data = data else {
                completion(.failure(URLError(.badServerResponse)))
                return
            }
            do {
                let decoded = try JSONDecoder().decode(PushRegistrationResponse.self, from: data)
                completion(.success(decoded))
            } catch {
                completion(.failure(error))
            }
        }
        task.resume()
    }
}
