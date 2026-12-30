let outbox = Outbox()
let messages = [
    Message(recipient: "ops@example.com", subject: "Disk usage", body: "Volume /data is at 91% capacity.", channel: .email),
    Message(recipient: "+15550100", subject: "Deploy", body: "Release 4.2 is live on all hosts.", channel: .sms),
    Message(recipient: " ", subject: "Unassigned", body: "No recipient was set for this alert.", channel: .push),
]

outbox.send(messages)
print(outbox.describe(verbose: true))
print(render(messages: outbox.queued))
outbox.flush { print($0) }
print(outbox.describe())
