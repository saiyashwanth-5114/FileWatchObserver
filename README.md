## Project Title
FileWatch Observer

## Project Description
FileWatch Observer is an onchain registry for directory watches where trusted offchain agents report file creation, modification and deletion events. Each watch registers a hashed directory path and events are appended by reporters with a timestamp and reporter address.

## Project Vision
The vision is to provide an auditable event log for file system changes where offchain watchers push event proofs onchain. This helps create tamperproof audit trails for important directories or pipelines.

## Key Features
Register a watch for a directory path hashed for privacy. Offchain watchers report file events which the contract records with timestamps and reporter identity. Retrieve the event log for any watch id for auditing and verification.

## Future Scope
Add reporter staking and reputation to ensure high quality reporting. Add signed event payloads that include cryptographic evidence and links to archived snapshots. Provide event aggregation, alerting thresholds and onchain-triggered actions for automated workflows.

## Contract Details
Contract ID: CAYBBSZUKOPJ6VZNU3IOK54SSLZLURXLXJI5D252QFL2NM7MGPSZ5RJF
![alt text](image.png)