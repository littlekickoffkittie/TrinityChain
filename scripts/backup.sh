#!/bin/bash
set -e

# Define the directory to be backed up.
SOURCE_DIR="."
# Define where to store the backups.
BACKUP_DIR="backups"
# Create a timestamp for the backup file.
TIMESTAMP=$(date +"%Y%m%d_%H%M%S")
# The name of the backup file.
BACKUP_FILE="$BACKUP_DIR/trinitychain_backup_$TIMESTAMP.tar.gz"

# Create the backup directory if it doesn't exist.
mkdir -p $BACKUP_DIR

echo "Starting backup of $SOURCE_DIR..."
# Create a compressed archive of the source directory.
tar -czf $BACKUP_FILE --exclude=$BACKUP_DIR $SOURCE_DIR

echo "Backup created successfully: $BACKUP_FILE"
ls -lh $BACKUP_FILE
