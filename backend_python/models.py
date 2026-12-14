from typing import Optional, List
from datetime import datetime
from sqlmodel import SQLModel, Field, Relationship
from pydantic import BaseModel

# ----------------- DB Models -----------------

class Event(SQLModel, table=True):
    id: Optional[int] = Field(default=None, primary_key=True)
    public_id: str = Field(index=True, unique=True)
    host_token: str = Field(index=True, unique=True)
    title: str
    description: Optional[str] = None
    timezone: str = "UTC"
    slot_minutes: int = 30
    duration_minutes: int = 30
    start_date: str
    end_date: str
    daily_start_time: str
    daily_end_time: str
    location: Optional[str] = None
    meeting_url: Optional[str] = None
    results_visibility: str = "ALL"
    deadline: Optional[str] = None
    auto_finalize: bool = False
    agent_enabled: bool = False
    
    final_slot_start_utc: Optional[str] = None
    finalized_at: Optional[str] = None
    
    view_count: int = 0
    created_at: datetime = Field(default_factory=datetime.utcnow)
    
    participants: List["Participant"] = Relationship(back_populates="event")
    comments: List["EventComment"] = Relationship(back_populates="event")
    notes: List["EventNote"] = Relationship(back_populates="event")

class Participant(SQLModel, table=True):
    id: Optional[int] = Field(default=None, primary_key=True)
    event_id: int = Field(foreign_key="event.id")
    participant_token: str = Field(index=True, unique=True)
    display_name: str
    email: Optional[str] = None
    created_at: datetime = Field(default_factory=datetime.utcnow)
    
    event: Optional[Event] = Relationship(back_populates="participants")
    availabilities: List["AvailabilityItem"] = Relationship(back_populates="participant")

class AvailabilityItem(SQLModel, table=True):
    id: Optional[int] = Field(default=None, primary_key=True)
    participant_id: int = Field(foreign_key="participant.id")
    slot_start_utc: str = Field(index=True)
    weight: float = 1.0  # 1.0 = yes, 0.5 = maybe, 0.25 = bribe/possible, 0.0 = no
    
    participant: Optional[Participant] = Relationship(back_populates="availabilities")

class EventComment(SQLModel, table=True):
    id: Optional[int] = Field(default=None, primary_key=True)
    event_id: int = Field(foreign_key="event.id")
    participant_id: Optional[int] = None
    author_name: str
    content: str
    created_at: datetime = Field(default_factory=datetime.utcnow)
    
    event: Optional[Event] = Relationship(back_populates="comments")

class EventNote(SQLModel, table=True):
    id: Optional[int] = Field(default=None, primary_key=True)
    event_id: int = Field(foreign_key="event.id")
    content: str
    created_at: datetime = Field(default_factory=datetime.utcnow)
    updated_at: datetime = Field(default_factory=datetime.utcnow)
    
    event: Optional[Event] = Relationship(back_populates="notes")


# ----------------- DTO Schemas -----------------

class CreateEventRequest(BaseModel):
    title: str
    description: Optional[str] = None
    timezone: str = "UTC"
    slotMinutes: int = 30
    durationMinutes: int = 30
    startDate: str
    endDate: str
    dailyStartTime: str
    dailyEndTime: str
    location: Optional[str] = None
    meetingUrl: Optional[str] = None
    resultsVisibility: Optional[str] = "ALL"
    deadline: Optional[str] = None
    autoFinalize: Optional[bool] = False
    agentEnabled: Optional[bool] = False

class CreateEventResponse(BaseModel):
    publicId: str
    hostToken: str
    hostLink: str

class StatsDto(BaseModel):
    viewCount: int
    respondentCount: int

class FinalSelectionDto(BaseModel):
    slotStartUtc: str
    finalizedAt: Optional[str] = None

class EventDetailResponse(BaseModel):
    publicId: str
    title: str
    description: Optional[str] = None
    timezone: str
    slotMinutes: int
    durationMinutes: int
    startDate: str
    endDate: str
    dailyStartTime: str
    dailyEndTime: str
    location: Optional[str] = None
    meetingUrl: Optional[str] = None
    resultsVisibility: str
    candidateSlotsUtc: List[str]
    stats: StatsDto
    finalSelection: Optional[FinalSelectionDto] = None

class EventSummaryResponse(BaseModel):
    publicId: str
    title: str
    description: Optional[str] = None
    startDate: Optional[str] = None
    endDate: Optional[str] = None
    finalized: bool
    hostToken: str
    respondentCount: int
    viewCount: int
    createdAt: Optional[str] = None
    finalizedAt: Optional[str] = None
    deadline: Optional[str] = None

class JoinParticipantRequest(BaseModel):
    displayName: str
    email: Optional[str] = None

class JoinParticipantResponse(BaseModel):
    participantToken: str
    participantLink: str
    existingParticipant: bool

class AvailabilityItemDto(BaseModel):
    slotStartUtc: str
    weight: float

class PutAvailabilityRequest(BaseModel):
    items: List[AvailabilityItemDto]

class ParticipantAvailabilityResponse(BaseModel):
    displayName: str
    email: Optional[str] = None
    items: List[AvailabilityItemDto]

class SlotResultDto(BaseModel):
    slotStartUtc: str
    score: float
    percentOfMax: float
    yesCount: int
    maybeCount: int
    bribeCount: int
    noCount: int
    canAttend: List[str]
    cannotAttend: List[str]

class ResultsResponse(BaseModel):
    publicId: str
    timezone: str
    participantCount: int
    respondentCount: int
    finalSelection: Optional[FinalSelectionDto] = None
    participantDetailsVisible: bool = True
    topSlots: List[SlotResultDto]

class FinalizeEventRequest(BaseModel):
    slotStartUtc: str

class CreateCommentRequest(BaseModel):
    content: str

class EventCommentResponse(BaseModel):
    id: int
    eventId: int
    participantId: Optional[int] = None
    authorName: str
    content: str
    createdAt: str

class LookupEventsRequest(BaseModel):
    hostTokens: List[str]
